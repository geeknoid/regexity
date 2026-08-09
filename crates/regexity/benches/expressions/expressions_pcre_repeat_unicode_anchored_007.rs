//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_007";
regexity::regex!(
    Native0,
    "^(VLC) .{0,200}version (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(VLC) .{0,200}version (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(SAP NetWeaver Application Server) \\(1.0;(\\d{1})(\\d{2})\\)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(SAP NetWeaver Application Server) \\(1.0;(\\d{1})(\\d{2})\\)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\<([0-9]+)\\>(.*)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\<([0-9]+)\\>(.*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\<[0-9]{1,3}\\>[1-9]\\d{0,2}", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\<[0-9]{1,3}\\>[1-9]\\d{0,2}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^[\\{\\[]([-?\\d|*,\\.*]*)[\\}\\]](.*)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^[\\{\\[]([-?\\d|*,\\.*]*)[\\}\\]](.*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[\\'\\\"](.*)[\\'\\\"]", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[\\'\\\"](.*)[\\'\\\"]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^['\"](.*)['\"]$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^['\"](.*)['\"]$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[A-Za-z]\\w{3,}$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[A-Za-z]\\w{3,}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[1-5]\\d{2}$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[1-5]\\d{2}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[1-9]\\d{1,9}$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[1-9]\\d{1,9}$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[0-9]\\d{1,9}$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[0-9]\\d{1,9}$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[+-]\\d{2}:\\d{2}$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[+-]\\d{2}:\\d{2}$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\A[a-zA-Z_]\\w*\\z", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\A[a-zA-Z_]\\w*\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\A[a-zA-Z][^\\s\\/>]*\\z", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\A[a-zA-Z][^\\s\\/>]*\\z", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\A[A-Z]\\w*\\z", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\A[A-Z]\\w*\\z", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\A[a-z_]\\w*\\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\A[a-z_]\\w*\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[\\{\\[][-?\\d|*,\\.*]*[\\}\\]]", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[\\{\\[][-?\\d|*,\\.*]*[\\}\\]]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\A[a-zA-Z_]\\w*[!?=]?\\z", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\A[a-zA-Z_]\\w*[!?=]?\\z", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\A[a-zA-Z_]\\w*[!?]?\\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\A[a-zA-Z_]\\w*[!?]?\\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[a-z][a-z\\d+.-]*://", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[a-z][a-z\\d+.-]*://", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^.+?\\.([^.]+)$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^.+?\\.([^.]+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\A(\\w|[.-])+\\z", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\A(\\w|[.-])+\\z", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[ \\t]+(.*)$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[ \\t]+(.*)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\A[-+.a-z0-9]+:.+", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\A[-+.a-z0-9]+:.+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[a-z-_]+:\\s+.+", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[a-z-_]+:\\s+.+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\s+(\\d+\\ssequences\\sof\\slength\\s\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\s+(\\d+\\ssequences\\sof\\slength\\s\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\s+(\\-?\\d+\\.\\d+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\s+(\\-?\\d+\\.\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\s+(ATGC\\sratios:\\s+(?:\\S+\\s+\\S+\\s+\\S+\\s+\\S+))",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\s+(ATGC\\sratios:\\s+(?:\\S+\\s+\\S+\\s+\\S+\\s+\\S+))",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\s+(\\d+)\\snucleotides\\sto\\sbe\\sprocessed\\sin\\s(\\d+)\\ssequences",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^\\s+(\\d+)\\snucleotides\\sto\\sbe\\sprocessed\\sin\\s(\\d+)\\ssequences",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^\\s+(.*?)\\s*\\[\\s*(.*)\\s*\\]$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s+(.*?)\\s*\\[\\s*(.*)\\s*\\]$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[\\w\\_\\-\\. ]+$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[\\w\\_\\-\\. ]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[\\@0-9a-z\\.\\s_\\-]+$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[\\@0-9a-z\\.\\s_\\-]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9607usize,
        id: "48b640684979bb17",
        pattern: "^(VLC) .{0,200}version (\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 9595usize,
        id: "ec75f0e3b67e831e",
        pattern: "^(SAP NetWeaver Application Server) \\(1.0;(\\d{1})(\\d{2})\\)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 11856usize,
        id: "ed54471cb10d29e4",
        pattern: "^\\<([0-9]+)\\>(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/in_syslog.rb",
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
        index: 11857usize,
        id: "4b3b350ff52c36d8",
        pattern: "^\\<[0-9]{1,3}\\>[1-9]\\d{0,2}",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_syslog.rb",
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
        index: 11316usize,
        id: "be6ae8d82153b153",
        pattern: "^[\\{\\[]([-?\\d|*,\\.*]*)[\\}\\]](.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Translation/MessageSelector.php",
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
        index: 11229usize,
        id: "a010d7b5a3a16346",
        pattern: "^[\\'\\\"](.*)[\\'\\\"]",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/SNMP_util.pm",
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
        index: 10953usize,
        id: "fe8745db9788a7e6",
        pattern: "^['\"](.*)['\"]$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Auth/Middleware/Authorize.php",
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
        index: 11210usize,
        id: "811107dec698c47f",
        pattern: "^[A-Za-z]\\w{3,}$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Theme/Command/ThemeCreateCommand.php",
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
        index: 11130usize,
        id: "aadf7855d1d2535e",
        pattern: "^[1-5]\\d{2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/HeaderProcessor.php",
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
        index: 11134usize,
        id: "b76f6d16da9ed3d4",
        pattern: "^[1-9]\\d{1,9}$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Plugins/Transformations/Abs/DateFormatTransformationsPlugin.php",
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
        index: 11060usize,
        id: "e5bfb06e57d1481d",
        pattern: "^[0-9]\\d{1,9}$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Plugins/Transformations/Abs/DateFormatTransformationsPlugin.php",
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
        index: 10979usize,
        id: "6e0cb8912e9d37c7",
        pattern: "^[+-]\\d{2}:\\d{2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/db/Db.php",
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
        index: 7161usize,
        id: "376bc6e7cecbfeb6",
        pattern: "\\A[a-zA-Z_]\\w*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activemodel/lib/active_model/attribute_methods.rb",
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
        index: 7154usize,
        id: "3fa4e19d08cd36ce",
        pattern: "\\A[a-zA-Z][^\\s\\/>]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/helpers/tag_helper.rb",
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
        index: 7109usize,
        id: "6f229aadb553991f",
        pattern: "\\A[A-Z]\\w*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/pcore.rb",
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
        index: 7169usize,
        id: "fea7b8e42bbd70b4",
        pattern: "\\A[a-z_]\\w*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 11317usize,
        id: "b718f47f8130d45b",
        pattern: "^[\\{\\[][-?\\d|*,\\.*]*[\\}\\]]",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Translation/MessageSelector.php",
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
        index: 7159usize,
        id: "810afa09b00e6b0e",
        pattern: "\\A[a-zA-Z_]\\w*[!?=]?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activemodel/lib/active_model/attribute_methods.rb",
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
        index: 7160usize,
        id: "c2bf69e14b8d2c97",
        pattern: "\\A[a-zA-Z_]\\w*[!?]?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activemodel/lib/active_model/attribute_methods.rb",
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
        index: 11649usize,
        id: "d6ec447361a2eaa3",
        pattern: "^[a-z][a-z\\d+.-]*://",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 10406usize,
        id: "0e35fd9e837c5ad1",
        pattern: "^.+?\\.([^.]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/post.php",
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
        index: 7044usize,
        id: "5b5a81c93f54a6f8",
        pattern: "\\A(\\w|[.-])+\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/View/StringTemplate.php",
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
        index: 10927usize,
        id: "58ebde9c40ffc183",
        pattern: "^[ \\t]+(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 7099usize,
        id: "8bb5b31ff4c88a6e",
        pattern: "\\A[-+.a-z0-9]+:.+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Converter.pm",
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
        index: 11435usize,
        id: "8cbd446a80e4ec0d",
        pattern: "^[a-z-_]+:\\s+.+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/import.php",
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
        index: 12262usize,
        id: "35d9dab0e18f18c9",
        pattern: "^\\s+(\\d+\\ssequences\\sof\\slength\\s\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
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
        index: 12260usize,
        id: "8e6e97712ff2d9a8",
        pattern: "^\\s+(\\-?\\d+\\.\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Matrix/IO/phylip.pm",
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
        index: 12258usize,
        id: "04cbbfbae44b9402",
        pattern: "^\\s+(ATGC\\sratios:\\s+(?:\\S+\\s+\\S+\\s+\\S+\\s+\\S+))",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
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
        index: 12261usize,
        id: "3238f9ed45680942",
        pattern: "^\\s+(\\d+)\\snucleotides\\sto\\sbe\\sprocessed\\sin\\s(\\d+)\\ssequences",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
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
        index: 12255usize,
        id: "fbe1a734cb61133f",
        pattern: "^\\s+(.*?)\\s*\\[\\s*(.*)\\s*\\]$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/service/openrc.rb",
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
        index: 11301usize,
        id: "05046ba2c13cbe33",
        pattern: "^[\\w\\_\\-\\. ]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/AppModel.php",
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
        index: 11241usize,
        id: "101d77f7a861aac5",
        pattern: "^[\\@0-9a-z\\.\\s_\\-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/editor/traits/FileSystemFunctions.php",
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
    fn setup_native_48b640684979bb17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48B640684979BB17,
        GROUP_NAME,
        "count_pcre_vlc_0_200_version_48b640684979bb17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48b640684979bb17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48b640684979bb17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48b640684979bb17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48b640684979bb17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48b640684979bb17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48b640684979bb17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48b640684979bb17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48b640684979bb17)]
    #[bench::space_run(args = (8usize), setup = setup_native_48b640684979bb17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48b640684979bb17)]
    #[bench::alternating(args = (10usize), setup = setup_native_48b640684979bb17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48b640684979bb17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48b640684979bb17)]
    fn native_48b640684979bb17(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48b640684979bb17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48b640684979bb17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48B640684979BB17,
        GROUP_NAME,
        "count_rust_vlc_0_200_version_48b640684979bb17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48b640684979bb17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48b640684979bb17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48b640684979bb17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48b640684979bb17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48b640684979bb17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48b640684979bb17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48b640684979bb17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48b640684979bb17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48b640684979bb17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48b640684979bb17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48b640684979bb17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48b640684979bb17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48b640684979bb17)]
    fn rust_48b640684979bb17(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48b640684979bb17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48b640684979bb17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48B640684979BB17,
        GROUP_NAME,
        "count_rust_vlc_0_200_version_48b640684979bb17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48b640684979bb17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48b640684979bb17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48b640684979bb17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48b640684979bb17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48b640684979bb17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48b640684979bb17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48b640684979bb17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48b640684979bb17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48b640684979bb17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48b640684979bb17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48b640684979bb17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48b640684979bb17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48b640684979bb17)]
    fn reference_48b640684979bb17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48b640684979bb17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec75f0e3b67e831e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC75F0E3B67E831E,
        GROUP_NAME,
        "count_pcre_sap_netweaver_application_se_ec75f0e3b67e831e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec75f0e3b67e831e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec75f0e3b67e831e)]
    fn native_ec75f0e3b67e831e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec75f0e3b67e831e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec75f0e3b67e831e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC75F0E3B67E831E,
        GROUP_NAME,
        "count_rust_sap_netweaver_application_se_ec75f0e3b67e831e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec75f0e3b67e831e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec75f0e3b67e831e)]
    fn rust_ec75f0e3b67e831e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec75f0e3b67e831e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec75f0e3b67e831e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC75F0E3B67E831E,
        GROUP_NAME,
        "count_rust_sap_netweaver_application_se_ec75f0e3b67e831e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec75f0e3b67e831e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec75f0e3b67e831e)]
    fn reference_ec75f0e3b67e831e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec75f0e3b67e831e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed54471cb10d29e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_ED54471CB10D29E4, GROUP_NAME, "count_pcre_0_9_ed54471cb10d29e4")]
    #[bench::empty(args = (0usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed54471cb10d29e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed54471cb10d29e4)]
    fn native_ed54471cb10d29e4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed54471cb10d29e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed54471cb10d29e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ED54471CB10D29E4, GROUP_NAME, "count_rust_0_9_ed54471cb10d29e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed54471cb10d29e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed54471cb10d29e4)]
    fn rust_ed54471cb10d29e4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed54471cb10d29e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed54471cb10d29e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED54471CB10D29E4,
        GROUP_NAME,
        "count_rust_0_9_ed54471cb10d29e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed54471cb10d29e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed54471cb10d29e4)]
    fn reference_ed54471cb10d29e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed54471cb10d29e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b3b350ff52c36d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B3B350FF52C36D8,
        GROUP_NAME,
        "count_pcre_0_9_1_3_4b3b350ff52c36d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b3b350ff52c36d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b3b350ff52c36d8)]
    fn native_4b3b350ff52c36d8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b3b350ff52c36d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b3b350ff52c36d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B3B350FF52C36D8,
        GROUP_NAME,
        "count_rust_0_9_1_3_4b3b350ff52c36d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b3b350ff52c36d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b3b350ff52c36d8)]
    fn rust_4b3b350ff52c36d8(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b3b350ff52c36d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b3b350ff52c36d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B3B350FF52C36D8,
        GROUP_NAME,
        "count_rust_0_9_1_3_4b3b350ff52c36d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b3b350ff52c36d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b3b350ff52c36d8)]
    fn reference_4b3b350ff52c36d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b3b350ff52c36d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be6ae8d82153b153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BE6AE8D82153B153, GROUP_NAME, "count_pcre_d_be6ae8d82153b153")]
    #[bench::empty(args = (0usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::space_run(args = (8usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::alternating(args = (10usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be6ae8d82153b153)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be6ae8d82153b153)]
    fn native_be6ae8d82153b153(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be6ae8d82153b153"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be6ae8d82153b153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE6AE8D82153B153, GROUP_NAME, "count_rust_d_be6ae8d82153b153")]
    #[bench::empty(args = (0usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be6ae8d82153b153)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be6ae8d82153b153)]
    fn rust_be6ae8d82153b153(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be6ae8d82153b153"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be6ae8d82153b153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE6AE8D82153B153,
        GROUP_NAME,
        "count_rust_d_be6ae8d82153b153"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be6ae8d82153b153)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be6ae8d82153b153)]
    fn reference_be6ae8d82153b153(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be6ae8d82153b153"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a010d7b5a3a16346(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A010D7B5A3A16346,
        GROUP_NAME,
        "count_pcre_pattern_a010d7b5a3a16346"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::space_run(args = (8usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::alternating(args = (10usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a010d7b5a3a16346)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a010d7b5a3a16346)]
    fn native_a010d7b5a3a16346(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a010d7b5a3a16346"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a010d7b5a3a16346(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A010D7B5A3A16346,
        GROUP_NAME,
        "count_rust_pattern_a010d7b5a3a16346"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a010d7b5a3a16346)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a010d7b5a3a16346)]
    fn rust_a010d7b5a3a16346(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a010d7b5a3a16346"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a010d7b5a3a16346(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A010D7B5A3A16346,
        GROUP_NAME,
        "count_rust_pattern_a010d7b5a3a16346"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a010d7b5a3a16346)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a010d7b5a3a16346)]
    fn reference_a010d7b5a3a16346(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a010d7b5a3a16346"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe8745db9788a7e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE8745DB9788A7E6,
        GROUP_NAME,
        "count_pcre_pattern_fe8745db9788a7e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe8745db9788a7e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe8745db9788a7e6)]
    fn native_fe8745db9788a7e6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe8745db9788a7e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe8745db9788a7e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE8745DB9788A7E6,
        GROUP_NAME,
        "count_rust_pattern_fe8745db9788a7e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe8745db9788a7e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe8745db9788a7e6)]
    fn rust_fe8745db9788a7e6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe8745db9788a7e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe8745db9788a7e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE8745DB9788A7E6,
        GROUP_NAME,
        "count_rust_pattern_fe8745db9788a7e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe8745db9788a7e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe8745db9788a7e6)]
    fn reference_fe8745db9788a7e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe8745db9788a7e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_811107dec698c47f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_811107DEC698C47F,
        GROUP_NAME,
        "count_pcre_a_za_z_w_811107dec698c47f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_811107dec698c47f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_811107dec698c47f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_811107dec698c47f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_811107dec698c47f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_811107dec698c47f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_811107dec698c47f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_811107dec698c47f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_811107dec698c47f)]
    #[bench::space_run(args = (8usize), setup = setup_native_811107dec698c47f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_811107dec698c47f)]
    #[bench::alternating(args = (10usize), setup = setup_native_811107dec698c47f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_811107dec698c47f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_811107dec698c47f)]
    fn native_811107dec698c47f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_811107dec698c47f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_811107dec698c47f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_811107DEC698C47F,
        GROUP_NAME,
        "count_rust_a_za_z_w_811107dec698c47f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_811107dec698c47f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_811107dec698c47f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_811107dec698c47f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_811107dec698c47f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_811107dec698c47f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_811107dec698c47f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_811107dec698c47f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_811107dec698c47f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_811107dec698c47f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_811107dec698c47f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_811107dec698c47f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_811107dec698c47f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_811107dec698c47f)]
    fn rust_811107dec698c47f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_811107dec698c47f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_811107dec698c47f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_811107DEC698C47F,
        GROUP_NAME,
        "count_rust_a_za_z_w_811107dec698c47f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_811107dec698c47f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_811107dec698c47f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_811107dec698c47f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_811107dec698c47f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_811107dec698c47f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_811107dec698c47f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_811107dec698c47f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_811107dec698c47f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_811107dec698c47f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_811107dec698c47f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_811107dec698c47f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_811107dec698c47f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_811107dec698c47f)]
    fn reference_811107dec698c47f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_811107dec698c47f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aadf7855d1d2535e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AADF7855D1D2535E,
        GROUP_NAME,
        "count_pcre_1_5_d_2_aadf7855d1d2535e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::space_run(args = (8usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::alternating(args = (10usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aadf7855d1d2535e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aadf7855d1d2535e)]
    fn native_aadf7855d1d2535e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aadf7855d1d2535e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aadf7855d1d2535e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AADF7855D1D2535E,
        GROUP_NAME,
        "count_rust_1_5_d_2_aadf7855d1d2535e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aadf7855d1d2535e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aadf7855d1d2535e)]
    fn rust_aadf7855d1d2535e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aadf7855d1d2535e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aadf7855d1d2535e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AADF7855D1D2535E,
        GROUP_NAME,
        "count_rust_1_5_d_2_aadf7855d1d2535e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aadf7855d1d2535e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aadf7855d1d2535e)]
    fn reference_aadf7855d1d2535e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aadf7855d1d2535e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b76f6d16da9ed3d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B76F6D16DA9ED3D4,
        GROUP_NAME,
        "count_pcre_1_9_d_1_b76f6d16da9ed3d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b76f6d16da9ed3d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b76f6d16da9ed3d4)]
    fn native_b76f6d16da9ed3d4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b76f6d16da9ed3d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b76f6d16da9ed3d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B76F6D16DA9ED3D4,
        GROUP_NAME,
        "count_rust_1_9_d_1_b76f6d16da9ed3d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b76f6d16da9ed3d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b76f6d16da9ed3d4)]
    fn rust_b76f6d16da9ed3d4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b76f6d16da9ed3d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b76f6d16da9ed3d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B76F6D16DA9ED3D4,
        GROUP_NAME,
        "count_rust_1_9_d_1_b76f6d16da9ed3d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b76f6d16da9ed3d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b76f6d16da9ed3d4)]
    fn reference_b76f6d16da9ed3d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b76f6d16da9ed3d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5bfb06e57d1481d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5BFB06E57D1481D,
        GROUP_NAME,
        "count_pcre_0_9_d_1_e5bfb06e57d1481d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5bfb06e57d1481d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5bfb06e57d1481d)]
    fn native_e5bfb06e57d1481d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5bfb06e57d1481d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5bfb06e57d1481d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5BFB06E57D1481D,
        GROUP_NAME,
        "count_rust_0_9_d_1_e5bfb06e57d1481d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5bfb06e57d1481d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5bfb06e57d1481d)]
    fn rust_e5bfb06e57d1481d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5bfb06e57d1481d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5bfb06e57d1481d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5BFB06E57D1481D,
        GROUP_NAME,
        "count_rust_0_9_d_1_e5bfb06e57d1481d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5bfb06e57d1481d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5bfb06e57d1481d)]
    fn reference_e5bfb06e57d1481d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5bfb06e57d1481d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e0cb8912e9d37c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E0CB8912E9D37C7,
        GROUP_NAME,
        "count_pcre_d_2_d_2_6e0cb8912e9d37c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e0cb8912e9d37c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e0cb8912e9d37c7)]
    fn native_6e0cb8912e9d37c7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e0cb8912e9d37c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e0cb8912e9d37c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E0CB8912E9D37C7,
        GROUP_NAME,
        "count_rust_d_2_d_2_6e0cb8912e9d37c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e0cb8912e9d37c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e0cb8912e9d37c7)]
    fn rust_6e0cb8912e9d37c7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e0cb8912e9d37c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e0cb8912e9d37c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E0CB8912E9D37C7,
        GROUP_NAME,
        "count_rust_d_2_d_2_6e0cb8912e9d37c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e0cb8912e9d37c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e0cb8912e9d37c7)]
    fn reference_6e0cb8912e9d37c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e0cb8912e9d37c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_376bc6e7cecbfeb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_376BC6E7CECBFEB6,
        GROUP_NAME,
        "count_rust_a_a_za_z_376bc6e7cecbfeb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_376bc6e7cecbfeb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_376bc6e7cecbfeb6)]
    fn rust_376bc6e7cecbfeb6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_376bc6e7cecbfeb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_376bc6e7cecbfeb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_376BC6E7CECBFEB6,
        GROUP_NAME,
        "count_rust_a_a_za_z_376bc6e7cecbfeb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_376bc6e7cecbfeb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_376bc6e7cecbfeb6)]
    fn reference_376bc6e7cecbfeb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_376bc6e7cecbfeb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fa4e19d08cd36ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FA4E19D08CD36CE,
        GROUP_NAME,
        "count_rust_a_a_za_z_3fa4e19d08cd36ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fa4e19d08cd36ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fa4e19d08cd36ce)]
    fn rust_3fa4e19d08cd36ce(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fa4e19d08cd36ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fa4e19d08cd36ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FA4E19D08CD36CE,
        GROUP_NAME,
        "count_rust_a_a_za_z_3fa4e19d08cd36ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fa4e19d08cd36ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fa4e19d08cd36ce)]
    fn reference_3fa4e19d08cd36ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fa4e19d08cd36ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f229aadb553991f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F229AADB553991F,
        GROUP_NAME,
        "count_rust_a_a_z_w_6f229aadb553991f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f229aadb553991f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f229aadb553991f)]
    fn rust_6f229aadb553991f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f229aadb553991f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f229aadb553991f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F229AADB553991F,
        GROUP_NAME,
        "count_rust_a_a_z_w_6f229aadb553991f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f229aadb553991f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f229aadb553991f)]
    fn reference_6f229aadb553991f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f229aadb553991f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fea7b8e42bbd70b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEA7B8E42BBD70B4,
        GROUP_NAME,
        "count_rust_a_a_z_w_fea7b8e42bbd70b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fea7b8e42bbd70b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fea7b8e42bbd70b4)]
    fn rust_fea7b8e42bbd70b4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fea7b8e42bbd70b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fea7b8e42bbd70b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEA7B8E42BBD70B4,
        GROUP_NAME,
        "count_rust_a_a_z_w_fea7b8e42bbd70b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fea7b8e42bbd70b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fea7b8e42bbd70b4)]
    fn reference_fea7b8e42bbd70b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fea7b8e42bbd70b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b718f47f8130d45b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B718F47F8130D45B, GROUP_NAME, "count_rust_d_b718f47f8130d45b")]
    #[bench::empty(args = (0usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b718f47f8130d45b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b718f47f8130d45b)]
    fn rust_b718f47f8130d45b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b718f47f8130d45b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b718f47f8130d45b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B718F47F8130D45B,
        GROUP_NAME,
        "count_rust_d_b718f47f8130d45b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b718f47f8130d45b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b718f47f8130d45b)]
    fn reference_b718f47f8130d45b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b718f47f8130d45b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_810afa09b00e6b0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_810AFA09B00E6B0E,
        GROUP_NAME,
        "count_rust_a_a_za_z_810afa09b00e6b0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_810afa09b00e6b0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_810afa09b00e6b0e)]
    fn rust_810afa09b00e6b0e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_810afa09b00e6b0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_810afa09b00e6b0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_810AFA09B00E6B0E,
        GROUP_NAME,
        "count_rust_a_a_za_z_810afa09b00e6b0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_810afa09b00e6b0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_810afa09b00e6b0e)]
    fn reference_810afa09b00e6b0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_810afa09b00e6b0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2bf69e14b8d2c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2BF69E14B8D2C97,
        GROUP_NAME,
        "count_rust_a_a_za_z_c2bf69e14b8d2c97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2bf69e14b8d2c97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2bf69e14b8d2c97)]
    fn rust_c2bf69e14b8d2c97(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2bf69e14b8d2c97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2bf69e14b8d2c97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2BF69E14B8D2C97,
        GROUP_NAME,
        "count_rust_a_a_za_z_c2bf69e14b8d2c97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2bf69e14b8d2c97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2bf69e14b8d2c97)]
    fn reference_c2bf69e14b8d2c97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2bf69e14b8d2c97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6ec447361a2eaa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6EC447361A2EAA3,
        GROUP_NAME,
        "count_rust_a_z_a_z_d6ec447361a2eaa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6ec447361a2eaa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6ec447361a2eaa3)]
    fn rust_d6ec447361a2eaa3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6ec447361a2eaa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6ec447361a2eaa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6EC447361A2EAA3,
        GROUP_NAME,
        "count_rust_a_z_a_z_d6ec447361a2eaa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6ec447361a2eaa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6ec447361a2eaa3)]
    fn reference_d6ec447361a2eaa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6ec447361a2eaa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e35fd9e837c5ad1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E35FD9E837C5AD1,
        GROUP_NAME,
        "count_pcre_pattern_0e35fd9e837c5ad1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e35fd9e837c5ad1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e35fd9e837c5ad1)]
    fn native_0e35fd9e837c5ad1(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e35fd9e837c5ad1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e35fd9e837c5ad1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E35FD9E837C5AD1,
        GROUP_NAME,
        "count_rust_pattern_0e35fd9e837c5ad1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e35fd9e837c5ad1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e35fd9e837c5ad1)]
    fn rust_0e35fd9e837c5ad1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e35fd9e837c5ad1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e35fd9e837c5ad1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E35FD9E837C5AD1,
        GROUP_NAME,
        "count_rust_pattern_0e35fd9e837c5ad1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e35fd9e837c5ad1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e35fd9e837c5ad1)]
    fn reference_0e35fd9e837c5ad1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e35fd9e837c5ad1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b5a81c93f54a6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B5A81C93F54A6F8, GROUP_NAME, "count_rust_a_w_z_5b5a81c93f54a6f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b5a81c93f54a6f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b5a81c93f54a6f8)]
    fn rust_5b5a81c93f54a6f8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b5a81c93f54a6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b5a81c93f54a6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B5A81C93F54A6F8,
        GROUP_NAME,
        "count_rust_a_w_z_5b5a81c93f54a6f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b5a81c93f54a6f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b5a81c93f54a6f8)]
    fn reference_5b5a81c93f54a6f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b5a81c93f54a6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58ebde9c40ffc183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_58EBDE9C40FFC183, GROUP_NAME, "count_pcre_t_58ebde9c40ffc183")]
    #[bench::empty(args = (0usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::space_run(args = (8usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::alternating(args = (10usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58ebde9c40ffc183)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58ebde9c40ffc183)]
    fn native_58ebde9c40ffc183(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58ebde9c40ffc183"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58ebde9c40ffc183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_58EBDE9C40FFC183, GROUP_NAME, "count_rust_t_58ebde9c40ffc183")]
    #[bench::empty(args = (0usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58ebde9c40ffc183)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58ebde9c40ffc183)]
    fn rust_58ebde9c40ffc183(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58ebde9c40ffc183"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58ebde9c40ffc183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58EBDE9C40FFC183,
        GROUP_NAME,
        "count_rust_t_58ebde9c40ffc183"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58ebde9c40ffc183)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58ebde9c40ffc183)]
    fn reference_58ebde9c40ffc183(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58ebde9c40ffc183"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bb5b31ff4c88a6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BB5B31FF4C88A6E,
        GROUP_NAME,
        "count_rust_a_a_z0_9_8bb5b31ff4c88a6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bb5b31ff4c88a6e)]
    fn rust_8bb5b31ff4c88a6e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bb5b31ff4c88a6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bb5b31ff4c88a6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BB5B31FF4C88A6E,
        GROUP_NAME,
        "count_rust_a_a_z0_9_8bb5b31ff4c88a6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bb5b31ff4c88a6e)]
    fn reference_8bb5b31ff4c88a6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bb5b31ff4c88a6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cbd446a80e4ec0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8CBD446A80E4EC0D, GROUP_NAME, "count_rust_a_z_s_8cbd446a80e4ec0d")]
    #[bench::empty(args = (0usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cbd446a80e4ec0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cbd446a80e4ec0d)]
    fn rust_8cbd446a80e4ec0d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cbd446a80e4ec0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cbd446a80e4ec0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CBD446A80E4EC0D,
        GROUP_NAME,
        "count_rust_a_z_s_8cbd446a80e4ec0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cbd446a80e4ec0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cbd446a80e4ec0d)]
    fn reference_8cbd446a80e4ec0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cbd446a80e4ec0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35d9dab0e18f18c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35D9DAB0E18F18C9,
        GROUP_NAME,
        "count_pcre_s_d_ssequences_sof_35d9dab0e18f18c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35d9dab0e18f18c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35d9dab0e18f18c9)]
    fn native_35d9dab0e18f18c9(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35d9dab0e18f18c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35d9dab0e18f18c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35D9DAB0E18F18C9,
        GROUP_NAME,
        "count_rust_s_d_ssequences_sof_35d9dab0e18f18c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35d9dab0e18f18c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35d9dab0e18f18c9)]
    fn rust_35d9dab0e18f18c9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35d9dab0e18f18c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35d9dab0e18f18c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35D9DAB0E18F18C9,
        GROUP_NAME,
        "count_rust_s_d_ssequences_sof_35d9dab0e18f18c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35d9dab0e18f18c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35d9dab0e18f18c9)]
    fn reference_35d9dab0e18f18c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35d9dab0e18f18c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e6e97712ff2d9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E6E97712FF2D9A8,
        GROUP_NAME,
        "count_pcre_s_d_d_8e6e97712ff2d9a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e6e97712ff2d9a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e6e97712ff2d9a8)]
    fn native_8e6e97712ff2d9a8(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e6e97712ff2d9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e6e97712ff2d9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E6E97712FF2D9A8, GROUP_NAME, "count_rust_s_d_d_8e6e97712ff2d9a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e6e97712ff2d9a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e6e97712ff2d9a8)]
    fn rust_8e6e97712ff2d9a8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e6e97712ff2d9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e6e97712ff2d9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E6E97712FF2D9A8,
        GROUP_NAME,
        "count_rust_s_d_d_8e6e97712ff2d9a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e6e97712ff2d9a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e6e97712ff2d9a8)]
    fn reference_8e6e97712ff2d9a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e6e97712ff2d9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04cbbfbae44b9402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04CBBFBAE44B9402,
        GROUP_NAME,
        "count_pcre_s_atgc_sratios_s_04cbbfbae44b9402"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::space_run(args = (8usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::alternating(args = (10usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04cbbfbae44b9402)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04cbbfbae44b9402)]
    fn native_04cbbfbae44b9402(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04cbbfbae44b9402"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04cbbfbae44b9402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04CBBFBAE44B9402,
        GROUP_NAME,
        "count_rust_s_atgc_sratios_s_04cbbfbae44b9402"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04cbbfbae44b9402)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04cbbfbae44b9402)]
    fn rust_04cbbfbae44b9402(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04cbbfbae44b9402"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04cbbfbae44b9402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04CBBFBAE44B9402,
        GROUP_NAME,
        "count_rust_s_atgc_sratios_s_04cbbfbae44b9402"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04cbbfbae44b9402)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04cbbfbae44b9402)]
    fn reference_04cbbfbae44b9402(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04cbbfbae44b9402"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3238f9ed45680942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3238F9ED45680942,
        GROUP_NAME,
        "count_pcre_s_d_snucleotides_sto_3238f9ed45680942"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3238f9ed45680942)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3238f9ed45680942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3238f9ed45680942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3238f9ed45680942)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3238f9ed45680942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3238f9ed45680942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3238f9ed45680942)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3238f9ed45680942)]
    #[bench::space_run(args = (8usize), setup = setup_native_3238f9ed45680942)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3238f9ed45680942)]
    #[bench::alternating(args = (10usize), setup = setup_native_3238f9ed45680942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3238f9ed45680942)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3238f9ed45680942)]
    fn native_3238f9ed45680942(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3238f9ed45680942"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3238f9ed45680942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3238F9ED45680942,
        GROUP_NAME,
        "count_rust_s_d_snucleotides_sto_3238f9ed45680942"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3238f9ed45680942)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3238f9ed45680942)]
    fn rust_3238f9ed45680942(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3238f9ed45680942"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3238f9ed45680942(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3238F9ED45680942,
        GROUP_NAME,
        "count_rust_s_d_snucleotides_sto_3238f9ed45680942"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3238f9ed45680942)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3238f9ed45680942)]
    fn reference_3238f9ed45680942(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3238f9ed45680942"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbe1a734cb61133f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBE1A734CB61133F,
        GROUP_NAME,
        "count_pcre_s_s_s_s_fbe1a734cb61133f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbe1a734cb61133f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbe1a734cb61133f)]
    fn native_fbe1a734cb61133f(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbe1a734cb61133f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbe1a734cb61133f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBE1A734CB61133F,
        GROUP_NAME,
        "count_rust_s_s_s_s_fbe1a734cb61133f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbe1a734cb61133f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbe1a734cb61133f)]
    fn rust_fbe1a734cb61133f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbe1a734cb61133f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbe1a734cb61133f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBE1A734CB61133F,
        GROUP_NAME,
        "count_rust_s_s_s_s_fbe1a734cb61133f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbe1a734cb61133f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbe1a734cb61133f)]
    fn reference_fbe1a734cb61133f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbe1a734cb61133f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05046ba2c13cbe33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_05046BA2C13CBE33, GROUP_NAME, "count_pcre_w_05046ba2c13cbe33")]
    #[bench::empty(args = (0usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::space_run(args = (8usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::alternating(args = (10usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05046ba2c13cbe33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05046ba2c13cbe33)]
    fn native_05046ba2c13cbe33(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05046ba2c13cbe33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05046ba2c13cbe33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_05046BA2C13CBE33, GROUP_NAME, "count_rust_w_05046ba2c13cbe33")]
    #[bench::empty(args = (0usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05046ba2c13cbe33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05046ba2c13cbe33)]
    fn rust_05046ba2c13cbe33(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05046ba2c13cbe33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05046ba2c13cbe33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05046BA2C13CBE33,
        GROUP_NAME,
        "count_rust_w_05046ba2c13cbe33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05046ba2c13cbe33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05046ba2c13cbe33)]
    fn reference_05046ba2c13cbe33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05046ba2c13cbe33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_101d77f7a861aac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_101D77F7A861AAC5,
        GROUP_NAME,
        "count_pcre_0_9a_z_s_101d77f7a861aac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::space_run(args = (8usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::alternating(args = (10usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_101d77f7a861aac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_101d77f7a861aac5)]
    fn native_101d77f7a861aac5(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_101d77f7a861aac5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_101d77f7a861aac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_101D77F7A861AAC5,
        GROUP_NAME,
        "count_rust_0_9a_z_s_101d77f7a861aac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_101d77f7a861aac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_101d77f7a861aac5)]
    fn rust_101d77f7a861aac5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_101d77f7a861aac5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_101d77f7a861aac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_101D77F7A861AAC5,
        GROUP_NAME,
        "count_rust_0_9a_z_s_101d77f7a861aac5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_101d77f7a861aac5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_101d77f7a861aac5)]
    fn reference_101d77f7a861aac5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_101d77f7a861aac5"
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
                criterion::BenchmarkId::new(NATIVE_48B640684979BB17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48b640684979bb17(regime);
                    bencher.iter(|| native_48b640684979bb17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48B640684979BB17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48b640684979bb17(regime);
                    bencher.iter(|| rust_48b640684979bb17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48B640684979BB17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48b640684979bb17(regime);
                    bencher.iter(|| reference_48b640684979bb17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC75F0E3B67E831E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec75f0e3b67e831e(regime);
                    bencher.iter(|| native_ec75f0e3b67e831e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC75F0E3B67E831E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec75f0e3b67e831e(regime);
                    bencher.iter(|| rust_ec75f0e3b67e831e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC75F0E3B67E831E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec75f0e3b67e831e(regime);
                    bencher.iter(|| reference_ec75f0e3b67e831e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED54471CB10D29E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed54471cb10d29e4(regime);
                    bencher.iter(|| native_ed54471cb10d29e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED54471CB10D29E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed54471cb10d29e4(regime);
                    bencher.iter(|| rust_ed54471cb10d29e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED54471CB10D29E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed54471cb10d29e4(regime);
                    bencher.iter(|| reference_ed54471cb10d29e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B3B350FF52C36D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b3b350ff52c36d8(regime);
                    bencher.iter(|| native_4b3b350ff52c36d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B3B350FF52C36D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b3b350ff52c36d8(regime);
                    bencher.iter(|| rust_4b3b350ff52c36d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B3B350FF52C36D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b3b350ff52c36d8(regime);
                    bencher.iter(|| reference_4b3b350ff52c36d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE6AE8D82153B153.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be6ae8d82153b153(regime);
                    bencher.iter(|| native_be6ae8d82153b153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE6AE8D82153B153.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be6ae8d82153b153(regime);
                    bencher.iter(|| rust_be6ae8d82153b153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE6AE8D82153B153.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be6ae8d82153b153(regime);
                    bencher.iter(|| reference_be6ae8d82153b153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A010D7B5A3A16346.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a010d7b5a3a16346(regime);
                    bencher.iter(|| native_a010d7b5a3a16346(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A010D7B5A3A16346.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a010d7b5a3a16346(regime);
                    bencher.iter(|| rust_a010d7b5a3a16346(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A010D7B5A3A16346.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a010d7b5a3a16346(regime);
                    bencher.iter(|| reference_a010d7b5a3a16346(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE8745DB9788A7E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe8745db9788a7e6(regime);
                    bencher.iter(|| native_fe8745db9788a7e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE8745DB9788A7E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe8745db9788a7e6(regime);
                    bencher.iter(|| rust_fe8745db9788a7e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE8745DB9788A7E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe8745db9788a7e6(regime);
                    bencher.iter(|| reference_fe8745db9788a7e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_811107DEC698C47F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_811107dec698c47f(regime);
                    bencher.iter(|| native_811107dec698c47f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_811107DEC698C47F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_811107dec698c47f(regime);
                    bencher.iter(|| rust_811107dec698c47f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_811107DEC698C47F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_811107dec698c47f(regime);
                    bencher.iter(|| reference_811107dec698c47f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AADF7855D1D2535E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aadf7855d1d2535e(regime);
                    bencher.iter(|| native_aadf7855d1d2535e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AADF7855D1D2535E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aadf7855d1d2535e(regime);
                    bencher.iter(|| rust_aadf7855d1d2535e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AADF7855D1D2535E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aadf7855d1d2535e(regime);
                    bencher.iter(|| reference_aadf7855d1d2535e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B76F6D16DA9ED3D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b76f6d16da9ed3d4(regime);
                    bencher.iter(|| native_b76f6d16da9ed3d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B76F6D16DA9ED3D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b76f6d16da9ed3d4(regime);
                    bencher.iter(|| rust_b76f6d16da9ed3d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B76F6D16DA9ED3D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b76f6d16da9ed3d4(regime);
                    bencher.iter(|| reference_b76f6d16da9ed3d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5BFB06E57D1481D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5bfb06e57d1481d(regime);
                    bencher.iter(|| native_e5bfb06e57d1481d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5BFB06E57D1481D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5bfb06e57d1481d(regime);
                    bencher.iter(|| rust_e5bfb06e57d1481d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5BFB06E57D1481D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5bfb06e57d1481d(regime);
                    bencher.iter(|| reference_e5bfb06e57d1481d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E0CB8912E9D37C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e0cb8912e9d37c7(regime);
                    bencher.iter(|| native_6e0cb8912e9d37c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E0CB8912E9D37C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e0cb8912e9d37c7(regime);
                    bencher.iter(|| rust_6e0cb8912e9d37c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E0CB8912E9D37C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e0cb8912e9d37c7(regime);
                    bencher.iter(|| reference_6e0cb8912e9d37c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_376BC6E7CECBFEB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_376bc6e7cecbfeb6(regime);
                    bencher.iter(|| rust_376bc6e7cecbfeb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_376BC6E7CECBFEB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_376bc6e7cecbfeb6(regime);
                    bencher.iter(|| reference_376bc6e7cecbfeb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FA4E19D08CD36CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fa4e19d08cd36ce(regime);
                    bencher.iter(|| rust_3fa4e19d08cd36ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FA4E19D08CD36CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fa4e19d08cd36ce(regime);
                    bencher.iter(|| reference_3fa4e19d08cd36ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F229AADB553991F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f229aadb553991f(regime);
                    bencher.iter(|| rust_6f229aadb553991f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F229AADB553991F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f229aadb553991f(regime);
                    bencher.iter(|| reference_6f229aadb553991f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEA7B8E42BBD70B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fea7b8e42bbd70b4(regime);
                    bencher.iter(|| rust_fea7b8e42bbd70b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEA7B8E42BBD70B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fea7b8e42bbd70b4(regime);
                    bencher.iter(|| reference_fea7b8e42bbd70b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B718F47F8130D45B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b718f47f8130d45b(regime);
                    bencher.iter(|| rust_b718f47f8130d45b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B718F47F8130D45B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b718f47f8130d45b(regime);
                    bencher.iter(|| reference_b718f47f8130d45b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_810AFA09B00E6B0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_810afa09b00e6b0e(regime);
                    bencher.iter(|| rust_810afa09b00e6b0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_810AFA09B00E6B0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_810afa09b00e6b0e(regime);
                    bencher.iter(|| reference_810afa09b00e6b0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2BF69E14B8D2C97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2bf69e14b8d2c97(regime);
                    bencher.iter(|| rust_c2bf69e14b8d2c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2BF69E14B8D2C97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2bf69e14b8d2c97(regime);
                    bencher.iter(|| reference_c2bf69e14b8d2c97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6EC447361A2EAA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6ec447361a2eaa3(regime);
                    bencher.iter(|| rust_d6ec447361a2eaa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6EC447361A2EAA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6ec447361a2eaa3(regime);
                    bencher.iter(|| reference_d6ec447361a2eaa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E35FD9E837C5AD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e35fd9e837c5ad1(regime);
                    bencher.iter(|| native_0e35fd9e837c5ad1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E35FD9E837C5AD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e35fd9e837c5ad1(regime);
                    bencher.iter(|| rust_0e35fd9e837c5ad1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E35FD9E837C5AD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e35fd9e837c5ad1(regime);
                    bencher.iter(|| reference_0e35fd9e837c5ad1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B5A81C93F54A6F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b5a81c93f54a6f8(regime);
                    bencher.iter(|| rust_5b5a81c93f54a6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B5A81C93F54A6F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b5a81c93f54a6f8(regime);
                    bencher.iter(|| reference_5b5a81c93f54a6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58EBDE9C40FFC183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58ebde9c40ffc183(regime);
                    bencher.iter(|| native_58ebde9c40ffc183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58EBDE9C40FFC183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58ebde9c40ffc183(regime);
                    bencher.iter(|| rust_58ebde9c40ffc183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58EBDE9C40FFC183.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58ebde9c40ffc183(regime);
                    bencher.iter(|| reference_58ebde9c40ffc183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BB5B31FF4C88A6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bb5b31ff4c88a6e(regime);
                    bencher.iter(|| rust_8bb5b31ff4c88a6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BB5B31FF4C88A6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bb5b31ff4c88a6e(regime);
                    bencher.iter(|| reference_8bb5b31ff4c88a6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CBD446A80E4EC0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cbd446a80e4ec0d(regime);
                    bencher.iter(|| rust_8cbd446a80e4ec0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CBD446A80E4EC0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cbd446a80e4ec0d(regime);
                    bencher.iter(|| reference_8cbd446a80e4ec0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35D9DAB0E18F18C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35d9dab0e18f18c9(regime);
                    bencher.iter(|| native_35d9dab0e18f18c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35D9DAB0E18F18C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35d9dab0e18f18c9(regime);
                    bencher.iter(|| rust_35d9dab0e18f18c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35D9DAB0E18F18C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35d9dab0e18f18c9(regime);
                    bencher.iter(|| reference_35d9dab0e18f18c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E6E97712FF2D9A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e6e97712ff2d9a8(regime);
                    bencher.iter(|| native_8e6e97712ff2d9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E6E97712FF2D9A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e6e97712ff2d9a8(regime);
                    bencher.iter(|| rust_8e6e97712ff2d9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E6E97712FF2D9A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e6e97712ff2d9a8(regime);
                    bencher.iter(|| reference_8e6e97712ff2d9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04CBBFBAE44B9402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04cbbfbae44b9402(regime);
                    bencher.iter(|| native_04cbbfbae44b9402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04CBBFBAE44B9402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04cbbfbae44b9402(regime);
                    bencher.iter(|| rust_04cbbfbae44b9402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04CBBFBAE44B9402.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04cbbfbae44b9402(regime);
                    bencher.iter(|| reference_04cbbfbae44b9402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3238F9ED45680942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3238f9ed45680942(regime);
                    bencher.iter(|| native_3238f9ed45680942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3238F9ED45680942.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3238f9ed45680942(regime);
                    bencher.iter(|| rust_3238f9ed45680942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3238F9ED45680942.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3238f9ed45680942(regime);
                    bencher.iter(|| reference_3238f9ed45680942(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBE1A734CB61133F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbe1a734cb61133f(regime);
                    bencher.iter(|| native_fbe1a734cb61133f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBE1A734CB61133F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbe1a734cb61133f(regime);
                    bencher.iter(|| rust_fbe1a734cb61133f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBE1A734CB61133F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbe1a734cb61133f(regime);
                    bencher.iter(|| reference_fbe1a734cb61133f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05046BA2C13CBE33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05046ba2c13cbe33(regime);
                    bencher.iter(|| native_05046ba2c13cbe33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05046BA2C13CBE33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05046ba2c13cbe33(regime);
                    bencher.iter(|| rust_05046ba2c13cbe33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05046BA2C13CBE33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05046ba2c13cbe33(regime);
                    bencher.iter(|| reference_05046ba2c13cbe33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_101D77F7A861AAC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_101d77f7a861aac5(regime);
                    bencher.iter(|| native_101d77f7a861aac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_101D77F7A861AAC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_101d77f7a861aac5(regime);
                    bencher.iter(|| rust_101d77f7a861aac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_101D77F7A861AAC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_101d77f7a861aac5(regime);
                    bencher.iter(|| reference_101d77f7a861aac5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_48B640684979BB17 , RUST_48B640684979BB17 , REFERENCE_48B640684979BB17 , NATIVE_EC75F0E3B67E831E , RUST_EC75F0E3B67E831E , REFERENCE_EC75F0E3B67E831E , NATIVE_ED54471CB10D29E4 , RUST_ED54471CB10D29E4 , REFERENCE_ED54471CB10D29E4 , NATIVE_4B3B350FF52C36D8 , RUST_4B3B350FF52C36D8 , REFERENCE_4B3B350FF52C36D8 , NATIVE_BE6AE8D82153B153 , RUST_BE6AE8D82153B153 , REFERENCE_BE6AE8D82153B153 , NATIVE_A010D7B5A3A16346 , RUST_A010D7B5A3A16346 , REFERENCE_A010D7B5A3A16346 , NATIVE_FE8745DB9788A7E6 , RUST_FE8745DB9788A7E6 , REFERENCE_FE8745DB9788A7E6 , NATIVE_811107DEC698C47F , RUST_811107DEC698C47F , REFERENCE_811107DEC698C47F , NATIVE_AADF7855D1D2535E , RUST_AADF7855D1D2535E , REFERENCE_AADF7855D1D2535E , NATIVE_B76F6D16DA9ED3D4 , RUST_B76F6D16DA9ED3D4 , REFERENCE_B76F6D16DA9ED3D4 , NATIVE_E5BFB06E57D1481D , RUST_E5BFB06E57D1481D , REFERENCE_E5BFB06E57D1481D , NATIVE_6E0CB8912E9D37C7 , RUST_6E0CB8912E9D37C7 , REFERENCE_6E0CB8912E9D37C7 , RUST_376BC6E7CECBFEB6 , REFERENCE_376BC6E7CECBFEB6 , RUST_3FA4E19D08CD36CE , REFERENCE_3FA4E19D08CD36CE , RUST_6F229AADB553991F , REFERENCE_6F229AADB553991F , RUST_FEA7B8E42BBD70B4 , REFERENCE_FEA7B8E42BBD70B4 , RUST_B718F47F8130D45B , REFERENCE_B718F47F8130D45B , RUST_810AFA09B00E6B0E , REFERENCE_810AFA09B00E6B0E , RUST_C2BF69E14B8D2C97 , REFERENCE_C2BF69E14B8D2C97 , RUST_D6EC447361A2EAA3 , REFERENCE_D6EC447361A2EAA3 , NATIVE_0E35FD9E837C5AD1 , RUST_0E35FD9E837C5AD1 , REFERENCE_0E35FD9E837C5AD1 , RUST_5B5A81C93F54A6F8 , REFERENCE_5B5A81C93F54A6F8 , NATIVE_58EBDE9C40FFC183 , RUST_58EBDE9C40FFC183 , REFERENCE_58EBDE9C40FFC183 , RUST_8BB5B31FF4C88A6E , REFERENCE_8BB5B31FF4C88A6E , RUST_8CBD446A80E4EC0D , REFERENCE_8CBD446A80E4EC0D , NATIVE_35D9DAB0E18F18C9 , RUST_35D9DAB0E18F18C9 , REFERENCE_35D9DAB0E18F18C9 , NATIVE_8E6E97712FF2D9A8 , RUST_8E6E97712FF2D9A8 , REFERENCE_8E6E97712FF2D9A8 , NATIVE_04CBBFBAE44B9402 , RUST_04CBBFBAE44B9402 , REFERENCE_04CBBFBAE44B9402 , NATIVE_3238F9ED45680942 , RUST_3238F9ED45680942 , REFERENCE_3238F9ED45680942 , NATIVE_FBE1A734CB61133F , RUST_FBE1A734CB61133F , REFERENCE_FBE1A734CB61133F , NATIVE_05046BA2C13CBE33 , RUST_05046BA2C13CBE33 , REFERENCE_05046BA2C13CBE33 , NATIVE_101D77F7A861AAC5 , RUST_101D77F7A861AAC5 , REFERENCE_101D77F7A861AAC5] , } , } ,);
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
