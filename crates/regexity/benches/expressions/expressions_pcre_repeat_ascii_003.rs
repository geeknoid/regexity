//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_003";
regexity::regex!(Native0, "PostgreSQL ([0-9\\.]+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "PostgreSQL ([0-9\\.]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "i\\-mate ([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "i\\-mate ([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Palm([0-9]+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Palm([0-9]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Philips ([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Philips ([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "vodafone([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "vodafone([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?:ASUS)_([A-Za-z0-9\\-]+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?:ASUS)_([A-Za-z0-9\\-]+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\&([a-z\\_0-9\\-]+)\\=([a-z\\_0-9\\-/]+)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\&([a-z\\_0-9\\-]+)\\=([a-z\\_0-9\\-/]+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "Uid:\t([0-9]+)\t([0-9]+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "Uid:\t([0-9]+)\t([0-9]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "ROLE_MOD_(?P<type>[A-Z]+)_(?P<name>[A-Z0-9_]+)_(?P<auth>[A-Z]+)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "ROLE_MOD_(?P<type>[A-Z]+)_(?P<name>[A-Z0-9_]+)_(?P<auth>[A-Z]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\[([0-9a-f]+)\\-([0-9a-f]+)\\]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\[([0-9a-f]+)\\-([0-9a-f]+)\\]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\[([0-9]+)\\-([0-9]+)\\]", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\[([0-9]+)\\-([0-9]+)\\]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "plugins\\/([a-zA-z]+) ", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "plugins\\/([a-zA-z]+) ", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\{([a-z_0-9]+)\\}", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\{([a-z_0-9]+)\\}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "RAND\\(([0-9]+)\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "RAND\\(([0-9]+)\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\{([a-z]+)\\}", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\{([a-z]+)\\}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, " width=\"([0-9]+)\"", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, " width=\"([0-9]+)\"", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "plugins\\/([a-zA-z]+)\\/\\n", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "plugins\\/([a-zA-z]+)\\/\\n", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "<([a-zA-Z]+)>", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<([a-zA-Z]+)>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\{([0-9]+)\\}\\r\\n", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\{([0-9]+)\\}\\r\\n", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, " height=\"([0-9]+)\"", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, " height=\"([0-9]+)\"", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "define\\('_PS_DEBUG_PROFILING_', ([a-zA-Z]+)\\);",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "define\\('_PS_DEBUG_PROFILING_', ([a-zA-Z]+)\\);",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, " ([[:lower:]]+) ", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, " ([[:lower:]]+) ", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "pagename=\\$matches\\[([0-9]+)\\]",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "pagename=\\$matches\\[([0-9]+)\\]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "Piwik\\\\Plugins\\\\([a-zA-Z_0-9]+)\\\\",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "Piwik\\\\Plugins\\\\([a-zA-Z_0-9]+)\\\\",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "BB10; ([A-Za-z0-9\\- ]+)\\)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "BB10; ([A-Za-z0-9\\- ]+)\\)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "<\\/([a-z]+)>", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "<\\/([a-z]+)>", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "acer_([A-Za-z0-9]+)_", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "acer_([A-Za-z0-9]+)_", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "modules/([a-z0-9_-]+)/", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "modules/([a-z0-9_-]+)/", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "tests=\"([0-9]+)\"", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "tests=\"([0-9]+)\"", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "%# END BPS TAGGED BLOCK \\}\\}\\}(\\n+)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "%# END BPS TAGGED BLOCK \\}\\}\\}(\\n+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "# END BPS TAGGED BLOCK \\}\\}\\}(\\n+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "# END BPS TAGGED BLOCK \\}\\}\\}(\\n+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[-]([a-z]{2})", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[-]([a-z]{2})", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5084usize,
        id: "d0a5149cc4754b53",
        pattern: "PostgreSQL ([0-9\\.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/wallabag/wallabag/blob/f3beeb74b9f1ba188e1f3130465b51cf70a2b840/src/Command/InstallCommand.php",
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
        index: 13445usize,
        id: "d2cf86015f5c30de",
        pattern: "i\\-mate ([A-Za-z0-9]+)",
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
        index: 5071usize,
        id: "e862e9a1d3810fd5",
        pattern: "Palm([0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5076usize,
        id: "ed0c96914b7b3832",
        pattern: "Philips ([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 13897usize,
        id: "f8581be9674f482f",
        pattern: "vodafone([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 898usize,
        id: "ffcb6dfea994defb",
        pattern: "(?:ASUS)_([A-Za-z0-9\\-]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 6363usize,
        id: "0fd94fd00aee7067",
        pattern: "\\&([a-z\\_0-9\\-]+)\\=([a-z\\_0-9\\-/]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 5212usize,
        id: "2dad3358535c08c3",
        pattern: "Uid:\t([0-9]+)\t([0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/BackgroundJobsTool.php",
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
        index: 5104usize,
        id: "e0fb2963f127a82e",
        pattern: "ROLE_MOD_(?P<type>[A-Z]+)_(?P<name>[A-Z0-9_]+)_(?P<auth>[A-Z]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Access.php",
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
        index: 7341usize,
        id: "35e912e3e0860572",
        pattern: "\\[([0-9a-f]+)\\-([0-9a-f]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/IpAllowDeny.php",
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
        index: 7339usize,
        id: "dac9137b7364946c",
        pattern: "\\[([0-9]+)\\-([0-9]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/IpAllowDeny.php",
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
        index: 13649usize,
        id: "06d7ae74abae215e",
        pattern: "plugins\\/([a-zA-z]+) ",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/LanguagesManager/Commands/Update.php",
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
        index: 8474usize,
        id: "11b46a3385fe3046",
        pattern: "\\{([a-z_0-9]+)\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Advisory/Advisor.php",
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
        index: 5102usize,
        id: "15a8554aa2557f05",
        pattern: "RAND\\(([0-9]+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-query.php",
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
        index: 8473usize,
        id: "359ecc38a2585a9d",
        pattern: "\\{([a-z]+)\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_addressbook.php",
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
        index: 247usize,
        id: "383f089bd9b92cdc",
        pattern: " width=\"([0-9]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 13650usize,
        id: "3a13f7597107abad",
        pattern: "plugins\\/([a-zA-z]+)\\/\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/LanguagesManager/Commands/Update.php",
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
        index: 4260usize,
        id: "3b8d0d6ba901b4e1",
        pattern: "<([a-zA-Z]+)>",
        engine: "PHP PCRE2",
        url: "https://github.com/doctrine/orm/blob/d9b9ff73016bf598ae07515f97289ce8074e97a5/src/Proxy/ProxyFactory.php",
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
        index: 8461usize,
        id: "505359f7a080bc13",
        pattern: "\\{([0-9]+)\\}\\r\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap.php",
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
        index: 230usize,
        id: "5a281db3065171cf",
        pattern: " height=\"([0-9]+)\"",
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
        index: 13202usize,
        id: "689fd1c253a74202",
        pattern: "define\\('_PS_DEBUG_PROFILING_', ([a-zA-Z]+)\\);",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Adapter/Debug/DebugProfiling.php",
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
        index: 125usize,
        id: "738d5df50efd3b64",
        pattern: " ([[:lower:]]+) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/TestingAndDebugging/ProhibitNoStrict.pm",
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
        index: 13625usize,
        id: "8763c8deb6f49297",
        pattern: "pagename=\\$matches\\[([0-9]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/rewrite.php",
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
        index: 5078usize,
        id: "8aa0cf405eed5ff0",
        pattern: "Piwik\\\\Plugins\\\\([a-zA-Z_0-9]+)\\\\",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Plugin.php",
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
        index: 4652usize,
        id: "98a88113a8128f93",
        pattern: "BB10; ([A-Za-z0-9\\- ]+)\\)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4318usize,
        id: "bb666a77279d656e",
        pattern: "<\\/([a-z]+)>",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 13047usize,
        id: "d0e58b71054ee73c",
        pattern: "acer_([A-Za-z0-9]+)_",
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
        index: 13562usize,
        id: "f71612301b452008",
        pattern: "modules/([a-z0-9_-]+)/",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Mail.php",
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
        index: 13805usize,
        id: "fad7ed590b8e3de5",
        pattern: "tests=\"([0-9]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Reports/Junit.php",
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
        index: 342usize,
        id: "2bcc9cfc1366a937",
        pattern: "%# END BPS TAGGED BLOCK \\}\\}\\}(\\n+)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/license_tag",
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
        index: 293usize,
        id: "315c6e3534bd66fe",
        pattern: "# END BPS TAGGED BLOCK \\}\\}\\}(\\n+)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/license_tag",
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
        index: 5437usize,
        id: "0810fba61e8adc05",
        pattern: "[-]([a-z]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Common.php",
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
    fn setup_rust_d0a5149cc4754b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0A5149CC4754B53,
        GROUP_NAME,
        "count_rust_postgresql_0_9_d0a5149cc4754b53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0a5149cc4754b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0a5149cc4754b53)]
    fn rust_d0a5149cc4754b53(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0a5149cc4754b53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0a5149cc4754b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0A5149CC4754B53,
        GROUP_NAME,
        "count_rust_postgresql_0_9_d0a5149cc4754b53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0a5149cc4754b53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0a5149cc4754b53)]
    fn reference_d0a5149cc4754b53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0a5149cc4754b53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2cf86015f5c30de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2CF86015F5C30DE,
        GROUP_NAME,
        "count_rust_i_mate_a_za_d2cf86015f5c30de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2cf86015f5c30de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2cf86015f5c30de)]
    fn rust_d2cf86015f5c30de(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2cf86015f5c30de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2cf86015f5c30de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2CF86015F5C30DE,
        GROUP_NAME,
        "count_rust_i_mate_a_za_d2cf86015f5c30de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2cf86015f5c30de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2cf86015f5c30de)]
    fn reference_d2cf86015f5c30de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2cf86015f5c30de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e862e9a1d3810fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E862E9A1D3810FD5,
        GROUP_NAME,
        "count_rust_palm_0_9_e862e9a1d3810fd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e862e9a1d3810fd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e862e9a1d3810fd5)]
    fn rust_e862e9a1d3810fd5(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e862e9a1d3810fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e862e9a1d3810fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E862E9A1D3810FD5,
        GROUP_NAME,
        "count_rust_palm_0_9_e862e9a1d3810fd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e862e9a1d3810fd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e862e9a1d3810fd5)]
    fn reference_e862e9a1d3810fd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e862e9a1d3810fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed0c96914b7b3832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED0C96914B7B3832,
        GROUP_NAME,
        "count_rust_philips_a_za_z0_ed0c96914b7b3832"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed0c96914b7b3832)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed0c96914b7b3832)]
    fn rust_ed0c96914b7b3832(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed0c96914b7b3832"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed0c96914b7b3832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED0C96914B7B3832,
        GROUP_NAME,
        "count_rust_philips_a_za_z0_ed0c96914b7b3832"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed0c96914b7b3832)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed0c96914b7b3832)]
    fn reference_ed0c96914b7b3832(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed0c96914b7b3832"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8581be9674f482f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8581BE9674F482F,
        GROUP_NAME,
        "count_rust_vodafone_a_za_z0_f8581be9674f482f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8581be9674f482f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8581be9674f482f)]
    fn rust_f8581be9674f482f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8581be9674f482f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8581be9674f482f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8581BE9674F482F,
        GROUP_NAME,
        "count_rust_vodafone_a_za_z0_f8581be9674f482f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8581be9674f482f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8581be9674f482f)]
    fn reference_f8581be9674f482f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8581be9674f482f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffcb6dfea994defb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFCB6DFEA994DEFB,
        GROUP_NAME,
        "count_rust_asus_a_za_z0_ffcb6dfea994defb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffcb6dfea994defb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffcb6dfea994defb)]
    fn rust_ffcb6dfea994defb(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffcb6dfea994defb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffcb6dfea994defb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFCB6DFEA994DEFB,
        GROUP_NAME,
        "count_rust_asus_a_za_z0_ffcb6dfea994defb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffcb6dfea994defb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffcb6dfea994defb)]
    fn reference_ffcb6dfea994defb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffcb6dfea994defb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fd94fd00aee7067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FD94FD00AEE7067,
        GROUP_NAME,
        "count_pcre_a_z_0_9_0fd94fd00aee7067"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fd94fd00aee7067)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fd94fd00aee7067)]
    fn native_0fd94fd00aee7067(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fd94fd00aee7067"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fd94fd00aee7067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FD94FD00AEE7067,
        GROUP_NAME,
        "count_rust_a_z_0_9_0fd94fd00aee7067"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fd94fd00aee7067)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fd94fd00aee7067)]
    fn rust_0fd94fd00aee7067(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fd94fd00aee7067"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fd94fd00aee7067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FD94FD00AEE7067,
        GROUP_NAME,
        "count_rust_a_z_0_9_0fd94fd00aee7067"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fd94fd00aee7067)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fd94fd00aee7067)]
    fn reference_0fd94fd00aee7067(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fd94fd00aee7067"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dad3358535c08c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DAD3358535C08C3,
        GROUP_NAME,
        "count_rust_uid_0_9_0_2dad3358535c08c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dad3358535c08c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dad3358535c08c3)]
    fn rust_2dad3358535c08c3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dad3358535c08c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dad3358535c08c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DAD3358535C08C3,
        GROUP_NAME,
        "count_rust_uid_0_9_0_2dad3358535c08c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dad3358535c08c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dad3358535c08c3)]
    fn reference_2dad3358535c08c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dad3358535c08c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0fb2963f127a82e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0FB2963F127A82E,
        GROUP_NAME,
        "count_rust_role_mod_p_type_e0fb2963f127a82e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0fb2963f127a82e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0fb2963f127a82e)]
    fn rust_e0fb2963f127a82e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0fb2963f127a82e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0fb2963f127a82e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0FB2963F127A82E,
        GROUP_NAME,
        "count_rust_role_mod_p_type_e0fb2963f127a82e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0fb2963f127a82e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0fb2963f127a82e)]
    fn reference_e0fb2963f127a82e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0fb2963f127a82e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35e912e3e0860572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35E912E3E0860572,
        GROUP_NAME,
        "count_pcre_0_9a_f_0_35e912e3e0860572"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35e912e3e0860572)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35e912e3e0860572)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35e912e3e0860572)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35e912e3e0860572)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35e912e3e0860572)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35e912e3e0860572)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35e912e3e0860572)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35e912e3e0860572)]
    #[bench::space_run(args = (8usize), setup = setup_native_35e912e3e0860572)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35e912e3e0860572)]
    #[bench::alternating(args = (10usize), setup = setup_native_35e912e3e0860572)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35e912e3e0860572)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35e912e3e0860572)]
    fn native_35e912e3e0860572(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35e912e3e0860572"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35e912e3e0860572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35E912E3E0860572,
        GROUP_NAME,
        "count_rust_0_9a_f_0_35e912e3e0860572"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35e912e3e0860572)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35e912e3e0860572)]
    fn rust_35e912e3e0860572(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35e912e3e0860572"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35e912e3e0860572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35E912E3E0860572,
        GROUP_NAME,
        "count_rust_0_9a_f_0_35e912e3e0860572"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35e912e3e0860572)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35e912e3e0860572)]
    fn reference_35e912e3e0860572(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35e912e3e0860572"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dac9137b7364946c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAC9137B7364946C,
        GROUP_NAME,
        "count_pcre_0_9_0_9_dac9137b7364946c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dac9137b7364946c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dac9137b7364946c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dac9137b7364946c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dac9137b7364946c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dac9137b7364946c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dac9137b7364946c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dac9137b7364946c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dac9137b7364946c)]
    #[bench::space_run(args = (8usize), setup = setup_native_dac9137b7364946c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dac9137b7364946c)]
    #[bench::alternating(args = (10usize), setup = setup_native_dac9137b7364946c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dac9137b7364946c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dac9137b7364946c)]
    fn native_dac9137b7364946c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dac9137b7364946c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dac9137b7364946c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAC9137B7364946C,
        GROUP_NAME,
        "count_rust_0_9_0_9_dac9137b7364946c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dac9137b7364946c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dac9137b7364946c)]
    fn rust_dac9137b7364946c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dac9137b7364946c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dac9137b7364946c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAC9137B7364946C,
        GROUP_NAME,
        "count_rust_0_9_0_9_dac9137b7364946c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dac9137b7364946c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dac9137b7364946c)]
    fn reference_dac9137b7364946c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dac9137b7364946c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06d7ae74abae215e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06D7AE74ABAE215E,
        GROUP_NAME,
        "count_rust_plugins_a_za_z_06d7ae74abae215e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06d7ae74abae215e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06d7ae74abae215e)]
    fn rust_06d7ae74abae215e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06d7ae74abae215e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06d7ae74abae215e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06D7AE74ABAE215E,
        GROUP_NAME,
        "count_rust_plugins_a_za_z_06d7ae74abae215e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06d7ae74abae215e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06d7ae74abae215e)]
    fn reference_06d7ae74abae215e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06d7ae74abae215e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11b46a3385fe3046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11B46A3385FE3046,
        GROUP_NAME,
        "count_pcre_a_z_0_9_11b46a3385fe3046"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::space_run(args = (8usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::alternating(args = (10usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11b46a3385fe3046)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11b46a3385fe3046)]
    fn native_11b46a3385fe3046(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11b46a3385fe3046"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11b46a3385fe3046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11B46A3385FE3046,
        GROUP_NAME,
        "count_rust_a_z_0_9_11b46a3385fe3046"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11b46a3385fe3046)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11b46a3385fe3046)]
    fn rust_11b46a3385fe3046(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11b46a3385fe3046"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11b46a3385fe3046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11B46A3385FE3046,
        GROUP_NAME,
        "count_rust_a_z_0_9_11b46a3385fe3046"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11b46a3385fe3046)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11b46a3385fe3046)]
    fn reference_11b46a3385fe3046(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11b46a3385fe3046"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15a8554aa2557f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15A8554AA2557F05,
        GROUP_NAME,
        "count_rust_rand_0_9_15a8554aa2557f05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15a8554aa2557f05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15a8554aa2557f05)]
    fn rust_15a8554aa2557f05(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15a8554aa2557f05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15a8554aa2557f05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15A8554AA2557F05,
        GROUP_NAME,
        "count_rust_rand_0_9_15a8554aa2557f05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15a8554aa2557f05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15a8554aa2557f05)]
    fn reference_15a8554aa2557f05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15a8554aa2557f05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_359ecc38a2585a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_359ECC38A2585A9D, GROUP_NAME, "count_pcre_a_z_359ecc38a2585a9d")]
    #[bench::empty(args = (0usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_359ecc38a2585a9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_359ecc38a2585a9d)]
    fn native_359ecc38a2585a9d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_359ecc38a2585a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_359ecc38a2585a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_359ECC38A2585A9D, GROUP_NAME, "count_rust_a_z_359ecc38a2585a9d")]
    #[bench::empty(args = (0usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_359ecc38a2585a9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_359ecc38a2585a9d)]
    fn rust_359ecc38a2585a9d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_359ecc38a2585a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_359ecc38a2585a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_359ECC38A2585A9D,
        GROUP_NAME,
        "count_rust_a_z_359ecc38a2585a9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_359ecc38a2585a9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_359ecc38a2585a9d)]
    fn reference_359ecc38a2585a9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_359ecc38a2585a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_383f089bd9b92cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_383F089BD9B92CDC,
        GROUP_NAME,
        "count_rust_width_0_9_383f089bd9b92cdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_383f089bd9b92cdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_383f089bd9b92cdc)]
    fn rust_383f089bd9b92cdc(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_383f089bd9b92cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_383f089bd9b92cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_383F089BD9B92CDC,
        GROUP_NAME,
        "count_rust_width_0_9_383f089bd9b92cdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_383f089bd9b92cdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_383f089bd9b92cdc)]
    fn reference_383f089bd9b92cdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_383f089bd9b92cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a13f7597107abad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A13F7597107ABAD,
        GROUP_NAME,
        "count_rust_plugins_a_za_z_3a13f7597107abad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a13f7597107abad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a13f7597107abad)]
    fn rust_3a13f7597107abad(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a13f7597107abad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a13f7597107abad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A13F7597107ABAD,
        GROUP_NAME,
        "count_rust_plugins_a_za_z_3a13f7597107abad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a13f7597107abad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a13f7597107abad)]
    fn reference_3a13f7597107abad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a13f7597107abad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b8d0d6ba901b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B8D0D6BA901B4E1,
        GROUP_NAME,
        "count_pcre_a_za_z_3b8d0d6ba901b4e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b8d0d6ba901b4e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b8d0d6ba901b4e1)]
    fn native_3b8d0d6ba901b4e1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b8d0d6ba901b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b8d0d6ba901b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B8D0D6BA901B4E1,
        GROUP_NAME,
        "count_rust_a_za_z_3b8d0d6ba901b4e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b8d0d6ba901b4e1)]
    fn rust_3b8d0d6ba901b4e1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b8d0d6ba901b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b8d0d6ba901b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B8D0D6BA901B4E1,
        GROUP_NAME,
        "count_rust_a_za_z_3b8d0d6ba901b4e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b8d0d6ba901b4e1)]
    fn reference_3b8d0d6ba901b4e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b8d0d6ba901b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_505359f7a080bc13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_505359F7A080BC13,
        GROUP_NAME,
        "count_rust_0_9_r_n_505359f7a080bc13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_505359f7a080bc13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_505359f7a080bc13)]
    fn rust_505359f7a080bc13(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_505359f7a080bc13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_505359f7a080bc13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_505359F7A080BC13,
        GROUP_NAME,
        "count_rust_0_9_r_n_505359f7a080bc13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_505359f7a080bc13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_505359f7a080bc13)]
    fn reference_505359f7a080bc13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_505359f7a080bc13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a281db3065171cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A281DB3065171CF,
        GROUP_NAME,
        "count_rust_height_0_9_5a281db3065171cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a281db3065171cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a281db3065171cf)]
    fn rust_5a281db3065171cf(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a281db3065171cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a281db3065171cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A281DB3065171CF,
        GROUP_NAME,
        "count_rust_height_0_9_5a281db3065171cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a281db3065171cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a281db3065171cf)]
    fn reference_5a281db3065171cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a281db3065171cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_689fd1c253a74202(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_689FD1C253A74202,
        GROUP_NAME,
        "count_rust_define_ps_debug_profiling_689fd1c253a74202"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::space_run(args = (8usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::alternating(args = (10usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_689fd1c253a74202)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_689fd1c253a74202)]
    fn rust_689fd1c253a74202(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_689fd1c253a74202"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_689fd1c253a74202(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_689FD1C253A74202,
        GROUP_NAME,
        "count_rust_define_ps_debug_profiling_689fd1c253a74202"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_689fd1c253a74202)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_689fd1c253a74202)]
    fn reference_689fd1c253a74202(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_689fd1c253a74202"
        );
        std::hint::black_box(result)
    }
    fn setup_native_738d5df50efd3b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_738D5DF50EFD3B64,
        GROUP_NAME,
        "count_pcre_lower_738d5df50efd3b64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::space_run(args = (8usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::alternating(args = (10usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_738d5df50efd3b64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_738d5df50efd3b64)]
    fn native_738d5df50efd3b64(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_738d5df50efd3b64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_738d5df50efd3b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_738D5DF50EFD3B64, GROUP_NAME, "count_rust_lower_738d5df50efd3b64")]
    #[bench::empty(args = (0usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_738d5df50efd3b64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_738d5df50efd3b64)]
    fn rust_738d5df50efd3b64(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_738d5df50efd3b64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_738d5df50efd3b64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_738D5DF50EFD3B64,
        GROUP_NAME,
        "count_rust_lower_738d5df50efd3b64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_738d5df50efd3b64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_738d5df50efd3b64)]
    fn reference_738d5df50efd3b64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_738d5df50efd3b64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8763c8deb6f49297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8763C8DEB6F49297,
        GROUP_NAME,
        "count_rust_pagename_matches_0_9_8763c8deb6f49297"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8763c8deb6f49297)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8763c8deb6f49297)]
    fn rust_8763c8deb6f49297(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8763c8deb6f49297"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8763c8deb6f49297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8763C8DEB6F49297,
        GROUP_NAME,
        "count_rust_pagename_matches_0_9_8763c8deb6f49297"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8763c8deb6f49297)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8763c8deb6f49297)]
    fn reference_8763c8deb6f49297(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8763c8deb6f49297"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8aa0cf405eed5ff0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AA0CF405EED5FF0,
        GROUP_NAME,
        "count_rust_piwik_plugins_a_za_8aa0cf405eed5ff0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8aa0cf405eed5ff0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8aa0cf405eed5ff0)]
    fn rust_8aa0cf405eed5ff0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8aa0cf405eed5ff0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8aa0cf405eed5ff0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AA0CF405EED5FF0,
        GROUP_NAME,
        "count_rust_piwik_plugins_a_za_8aa0cf405eed5ff0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8aa0cf405eed5ff0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8aa0cf405eed5ff0)]
    fn reference_8aa0cf405eed5ff0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8aa0cf405eed5ff0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a88113a8128f93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A88113A8128F93,
        GROUP_NAME,
        "count_rust_bb10_a_za_z0_98a88113a8128f93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a88113a8128f93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a88113a8128f93)]
    fn rust_98a88113a8128f93(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a88113a8128f93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a88113a8128f93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A88113A8128F93,
        GROUP_NAME,
        "count_rust_bb10_a_za_z0_98a88113a8128f93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a88113a8128f93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a88113a8128f93)]
    fn reference_98a88113a8128f93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a88113a8128f93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb666a77279d656e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB666A77279D656E, GROUP_NAME, "count_rust_a_z_bb666a77279d656e")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb666a77279d656e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb666a77279d656e)]
    fn rust_bb666a77279d656e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb666a77279d656e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb666a77279d656e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB666A77279D656E,
        GROUP_NAME,
        "count_rust_a_z_bb666a77279d656e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb666a77279d656e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb666a77279d656e)]
    fn reference_bb666a77279d656e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb666a77279d656e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0e58b71054ee73c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0E58B71054EE73C,
        GROUP_NAME,
        "count_rust_acer_a_za_z0_d0e58b71054ee73c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0e58b71054ee73c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0e58b71054ee73c)]
    fn rust_d0e58b71054ee73c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0e58b71054ee73c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0e58b71054ee73c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0E58B71054EE73C,
        GROUP_NAME,
        "count_rust_acer_a_za_z0_d0e58b71054ee73c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0e58b71054ee73c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0e58b71054ee73c)]
    fn reference_d0e58b71054ee73c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0e58b71054ee73c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f71612301b452008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F71612301B452008,
        GROUP_NAME,
        "count_rust_modules_a_z0_9_f71612301b452008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f71612301b452008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f71612301b452008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f71612301b452008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f71612301b452008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f71612301b452008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f71612301b452008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f71612301b452008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f71612301b452008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f71612301b452008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f71612301b452008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f71612301b452008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f71612301b452008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f71612301b452008)]
    fn rust_f71612301b452008(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f71612301b452008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f71612301b452008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F71612301B452008,
        GROUP_NAME,
        "count_rust_modules_a_z0_9_f71612301b452008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f71612301b452008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f71612301b452008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f71612301b452008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f71612301b452008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f71612301b452008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f71612301b452008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f71612301b452008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f71612301b452008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f71612301b452008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f71612301b452008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f71612301b452008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f71612301b452008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f71612301b452008)]
    fn reference_f71612301b452008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f71612301b452008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fad7ed590b8e3de5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAD7ED590B8E3DE5,
        GROUP_NAME,
        "count_rust_tests_0_9_fad7ed590b8e3de5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fad7ed590b8e3de5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fad7ed590b8e3de5)]
    fn rust_fad7ed590b8e3de5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fad7ed590b8e3de5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fad7ed590b8e3de5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAD7ED590B8E3DE5,
        GROUP_NAME,
        "count_rust_tests_0_9_fad7ed590b8e3de5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fad7ed590b8e3de5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fad7ed590b8e3de5)]
    fn reference_fad7ed590b8e3de5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fad7ed590b8e3de5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bcc9cfc1366a937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BCC9CFC1366A937,
        GROUP_NAME,
        "count_rust_end_bps_tagged_block_2bcc9cfc1366a937"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bcc9cfc1366a937)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bcc9cfc1366a937)]
    fn rust_2bcc9cfc1366a937(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bcc9cfc1366a937"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bcc9cfc1366a937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BCC9CFC1366A937,
        GROUP_NAME,
        "count_rust_end_bps_tagged_block_2bcc9cfc1366a937"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bcc9cfc1366a937)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bcc9cfc1366a937)]
    fn reference_2bcc9cfc1366a937(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bcc9cfc1366a937"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_315c6e3534bd66fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_315C6E3534BD66FE,
        GROUP_NAME,
        "count_rust_end_bps_tagged_block_315c6e3534bd66fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_315c6e3534bd66fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_315c6e3534bd66fe)]
    fn rust_315c6e3534bd66fe(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_315c6e3534bd66fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_315c6e3534bd66fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_315C6E3534BD66FE,
        GROUP_NAME,
        "count_rust_end_bps_tagged_block_315c6e3534bd66fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_315c6e3534bd66fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_315c6e3534bd66fe)]
    fn reference_315c6e3534bd66fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_315c6e3534bd66fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0810fba61e8adc05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0810FBA61E8ADC05, GROUP_NAME, "count_rust_a_z_2_0810fba61e8adc05")]
    #[bench::empty(args = (0usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0810fba61e8adc05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0810fba61e8adc05)]
    fn rust_0810fba61e8adc05(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0810fba61e8adc05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0810fba61e8adc05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0810FBA61E8ADC05,
        GROUP_NAME,
        "count_rust_a_z_2_0810fba61e8adc05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0810fba61e8adc05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0810fba61e8adc05)]
    fn reference_0810fba61e8adc05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0810fba61e8adc05"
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
                criterion::BenchmarkId::new(RUST_D0A5149CC4754B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0a5149cc4754b53(regime);
                    bencher.iter(|| rust_d0a5149cc4754b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0A5149CC4754B53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0a5149cc4754b53(regime);
                    bencher.iter(|| reference_d0a5149cc4754b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2CF86015F5C30DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2cf86015f5c30de(regime);
                    bencher.iter(|| rust_d2cf86015f5c30de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2CF86015F5C30DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2cf86015f5c30de(regime);
                    bencher.iter(|| reference_d2cf86015f5c30de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E862E9A1D3810FD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e862e9a1d3810fd5(regime);
                    bencher.iter(|| rust_e862e9a1d3810fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E862E9A1D3810FD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e862e9a1d3810fd5(regime);
                    bencher.iter(|| reference_e862e9a1d3810fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED0C96914B7B3832.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed0c96914b7b3832(regime);
                    bencher.iter(|| rust_ed0c96914b7b3832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED0C96914B7B3832.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed0c96914b7b3832(regime);
                    bencher.iter(|| reference_ed0c96914b7b3832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8581BE9674F482F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8581be9674f482f(regime);
                    bencher.iter(|| rust_f8581be9674f482f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8581BE9674F482F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8581be9674f482f(regime);
                    bencher.iter(|| reference_f8581be9674f482f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFCB6DFEA994DEFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffcb6dfea994defb(regime);
                    bencher.iter(|| rust_ffcb6dfea994defb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFCB6DFEA994DEFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffcb6dfea994defb(regime);
                    bencher.iter(|| reference_ffcb6dfea994defb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FD94FD00AEE7067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fd94fd00aee7067(regime);
                    bencher.iter(|| native_0fd94fd00aee7067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FD94FD00AEE7067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fd94fd00aee7067(regime);
                    bencher.iter(|| rust_0fd94fd00aee7067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FD94FD00AEE7067.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fd94fd00aee7067(regime);
                    bencher.iter(|| reference_0fd94fd00aee7067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DAD3358535C08C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dad3358535c08c3(regime);
                    bencher.iter(|| rust_2dad3358535c08c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DAD3358535C08C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dad3358535c08c3(regime);
                    bencher.iter(|| reference_2dad3358535c08c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0FB2963F127A82E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0fb2963f127a82e(regime);
                    bencher.iter(|| rust_e0fb2963f127a82e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0FB2963F127A82E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0fb2963f127a82e(regime);
                    bencher.iter(|| reference_e0fb2963f127a82e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35E912E3E0860572.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35e912e3e0860572(regime);
                    bencher.iter(|| native_35e912e3e0860572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35E912E3E0860572.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35e912e3e0860572(regime);
                    bencher.iter(|| rust_35e912e3e0860572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35E912E3E0860572.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35e912e3e0860572(regime);
                    bencher.iter(|| reference_35e912e3e0860572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAC9137B7364946C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dac9137b7364946c(regime);
                    bencher.iter(|| native_dac9137b7364946c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAC9137B7364946C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dac9137b7364946c(regime);
                    bencher.iter(|| rust_dac9137b7364946c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAC9137B7364946C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dac9137b7364946c(regime);
                    bencher.iter(|| reference_dac9137b7364946c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06D7AE74ABAE215E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06d7ae74abae215e(regime);
                    bencher.iter(|| rust_06d7ae74abae215e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06D7AE74ABAE215E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06d7ae74abae215e(regime);
                    bencher.iter(|| reference_06d7ae74abae215e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11B46A3385FE3046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11b46a3385fe3046(regime);
                    bencher.iter(|| native_11b46a3385fe3046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11B46A3385FE3046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11b46a3385fe3046(regime);
                    bencher.iter(|| rust_11b46a3385fe3046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11B46A3385FE3046.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11b46a3385fe3046(regime);
                    bencher.iter(|| reference_11b46a3385fe3046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15A8554AA2557F05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15a8554aa2557f05(regime);
                    bencher.iter(|| rust_15a8554aa2557f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15A8554AA2557F05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15a8554aa2557f05(regime);
                    bencher.iter(|| reference_15a8554aa2557f05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_359ECC38A2585A9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_359ecc38a2585a9d(regime);
                    bencher.iter(|| native_359ecc38a2585a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_359ECC38A2585A9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_359ecc38a2585a9d(regime);
                    bencher.iter(|| rust_359ecc38a2585a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_359ECC38A2585A9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_359ecc38a2585a9d(regime);
                    bencher.iter(|| reference_359ecc38a2585a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_383F089BD9B92CDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_383f089bd9b92cdc(regime);
                    bencher.iter(|| rust_383f089bd9b92cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_383F089BD9B92CDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_383f089bd9b92cdc(regime);
                    bencher.iter(|| reference_383f089bd9b92cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A13F7597107ABAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a13f7597107abad(regime);
                    bencher.iter(|| rust_3a13f7597107abad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A13F7597107ABAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a13f7597107abad(regime);
                    bencher.iter(|| reference_3a13f7597107abad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B8D0D6BA901B4E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b8d0d6ba901b4e1(regime);
                    bencher.iter(|| native_3b8d0d6ba901b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B8D0D6BA901B4E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b8d0d6ba901b4e1(regime);
                    bencher.iter(|| rust_3b8d0d6ba901b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B8D0D6BA901B4E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b8d0d6ba901b4e1(regime);
                    bencher.iter(|| reference_3b8d0d6ba901b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_505359F7A080BC13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_505359f7a080bc13(regime);
                    bencher.iter(|| rust_505359f7a080bc13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_505359F7A080BC13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_505359f7a080bc13(regime);
                    bencher.iter(|| reference_505359f7a080bc13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A281DB3065171CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a281db3065171cf(regime);
                    bencher.iter(|| rust_5a281db3065171cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A281DB3065171CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a281db3065171cf(regime);
                    bencher.iter(|| reference_5a281db3065171cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_689FD1C253A74202.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_689fd1c253a74202(regime);
                    bencher.iter(|| rust_689fd1c253a74202(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_689FD1C253A74202.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_689fd1c253a74202(regime);
                    bencher.iter(|| reference_689fd1c253a74202(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_738D5DF50EFD3B64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_738d5df50efd3b64(regime);
                    bencher.iter(|| native_738d5df50efd3b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_738D5DF50EFD3B64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_738d5df50efd3b64(regime);
                    bencher.iter(|| rust_738d5df50efd3b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_738D5DF50EFD3B64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_738d5df50efd3b64(regime);
                    bencher.iter(|| reference_738d5df50efd3b64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8763C8DEB6F49297.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8763c8deb6f49297(regime);
                    bencher.iter(|| rust_8763c8deb6f49297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8763C8DEB6F49297.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8763c8deb6f49297(regime);
                    bencher.iter(|| reference_8763c8deb6f49297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AA0CF405EED5FF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8aa0cf405eed5ff0(regime);
                    bencher.iter(|| rust_8aa0cf405eed5ff0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AA0CF405EED5FF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8aa0cf405eed5ff0(regime);
                    bencher.iter(|| reference_8aa0cf405eed5ff0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A88113A8128F93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a88113a8128f93(regime);
                    bencher.iter(|| rust_98a88113a8128f93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A88113A8128F93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a88113a8128f93(regime);
                    bencher.iter(|| reference_98a88113a8128f93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB666A77279D656E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb666a77279d656e(regime);
                    bencher.iter(|| rust_bb666a77279d656e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB666A77279D656E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb666a77279d656e(regime);
                    bencher.iter(|| reference_bb666a77279d656e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0E58B71054EE73C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0e58b71054ee73c(regime);
                    bencher.iter(|| rust_d0e58b71054ee73c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0E58B71054EE73C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0e58b71054ee73c(regime);
                    bencher.iter(|| reference_d0e58b71054ee73c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F71612301B452008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f71612301b452008(regime);
                    bencher.iter(|| rust_f71612301b452008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F71612301B452008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f71612301b452008(regime);
                    bencher.iter(|| reference_f71612301b452008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAD7ED590B8E3DE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fad7ed590b8e3de5(regime);
                    bencher.iter(|| rust_fad7ed590b8e3de5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAD7ED590B8E3DE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fad7ed590b8e3de5(regime);
                    bencher.iter(|| reference_fad7ed590b8e3de5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BCC9CFC1366A937.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bcc9cfc1366a937(regime);
                    bencher.iter(|| rust_2bcc9cfc1366a937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BCC9CFC1366A937.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bcc9cfc1366a937(regime);
                    bencher.iter(|| reference_2bcc9cfc1366a937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_315C6E3534BD66FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_315c6e3534bd66fe(regime);
                    bencher.iter(|| rust_315c6e3534bd66fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_315C6E3534BD66FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_315c6e3534bd66fe(regime);
                    bencher.iter(|| reference_315c6e3534bd66fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0810FBA61E8ADC05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0810fba61e8adc05(regime);
                    bencher.iter(|| rust_0810fba61e8adc05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0810FBA61E8ADC05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0810fba61e8adc05(regime);
                    bencher.iter(|| reference_0810fba61e8adc05(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D0A5149CC4754B53 , REFERENCE_D0A5149CC4754B53 , RUST_D2CF86015F5C30DE , REFERENCE_D2CF86015F5C30DE , RUST_E862E9A1D3810FD5 , REFERENCE_E862E9A1D3810FD5 , RUST_ED0C96914B7B3832 , REFERENCE_ED0C96914B7B3832 , RUST_F8581BE9674F482F , REFERENCE_F8581BE9674F482F , RUST_FFCB6DFEA994DEFB , REFERENCE_FFCB6DFEA994DEFB , NATIVE_0FD94FD00AEE7067 , RUST_0FD94FD00AEE7067 , REFERENCE_0FD94FD00AEE7067 , RUST_2DAD3358535C08C3 , REFERENCE_2DAD3358535C08C3 , RUST_E0FB2963F127A82E , REFERENCE_E0FB2963F127A82E , NATIVE_35E912E3E0860572 , RUST_35E912E3E0860572 , REFERENCE_35E912E3E0860572 , NATIVE_DAC9137B7364946C , RUST_DAC9137B7364946C , REFERENCE_DAC9137B7364946C , RUST_06D7AE74ABAE215E , REFERENCE_06D7AE74ABAE215E , NATIVE_11B46A3385FE3046 , RUST_11B46A3385FE3046 , REFERENCE_11B46A3385FE3046 , RUST_15A8554AA2557F05 , REFERENCE_15A8554AA2557F05 , NATIVE_359ECC38A2585A9D , RUST_359ECC38A2585A9D , REFERENCE_359ECC38A2585A9D , RUST_383F089BD9B92CDC , REFERENCE_383F089BD9B92CDC , RUST_3A13F7597107ABAD , REFERENCE_3A13F7597107ABAD , NATIVE_3B8D0D6BA901B4E1 , RUST_3B8D0D6BA901B4E1 , REFERENCE_3B8D0D6BA901B4E1 , RUST_505359F7A080BC13 , REFERENCE_505359F7A080BC13 , RUST_5A281DB3065171CF , REFERENCE_5A281DB3065171CF , RUST_689FD1C253A74202 , REFERENCE_689FD1C253A74202 , NATIVE_738D5DF50EFD3B64 , RUST_738D5DF50EFD3B64 , REFERENCE_738D5DF50EFD3B64 , RUST_8763C8DEB6F49297 , REFERENCE_8763C8DEB6F49297 , RUST_8AA0CF405EED5FF0 , REFERENCE_8AA0CF405EED5FF0 , RUST_98A88113A8128F93 , REFERENCE_98A88113A8128F93 , RUST_BB666A77279D656E , REFERENCE_BB666A77279D656E , RUST_D0E58B71054EE73C , REFERENCE_D0E58B71054EE73C , RUST_F71612301B452008 , REFERENCE_F71612301B452008 , RUST_FAD7ED590B8E3DE5 , REFERENCE_FAD7ED590B8E3DE5 , RUST_2BCC9CFC1366A937 , REFERENCE_2BCC9CFC1366A937 , RUST_315C6E3534BD66FE , REFERENCE_315C6E3534BD66FE , RUST_0810FBA61E8ADC05 , REFERENCE_0810FBA61E8ADC05] , } , } ,);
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
