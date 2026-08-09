//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_009";
regexity::regex!(Native0, "^[^:=\"]+:[^:=\"]+=\"[^:=\"]+\"$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[^:=\"]+:[^:=\"]+=\"[^:=\"]+\"$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\d+\\.\\d+\\.\\d+\\.\\d+(.*)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\d+\\.\\d+\\.\\d+\\.\\d+(.*)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^\\s+private\\s+array\\s+\\$validTlds\\s+=\\s+\\[\\s*$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^\\s+private\\s+array\\s+\\$validTlds\\s+=\\s+\\[\\s*$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^.+\\|[0-9a-f]{40}$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^.+\\|[0-9a-f]{40}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\w+\\:\\s*(.*?)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\w+\\:\\s*(.*?)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[\\w-]+\\.[^ \\*]*$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[\\w-]+\\.[^ \\*]*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^.+ \\(?([0-9]{1,3},[0-9]{1,3},[0-9]{1,3},[0-9]{1,3},[0-9]+,[0-9]+)\\)?.*$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^.+ \\(?([0-9]{1,3},[0-9]{1,3},[0-9]{1,3},[0-9]{1,3},[0-9]+,[0-9]+)\\)?.*$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\(+(.*?(\\(\\))?)\\)+$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\(+(.*?(\\(\\))?)\\)+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(?:.\\xff){32}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(?:.\\xff){32}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-zA-Z]{2,5}\\d?$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-zA-Z]{2,5}\\d?$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[0-9]{3} ([0-9]+).*$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[0-9]{3} ([0-9]+).*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[0-9]{3} \"(.+)\".*$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[0-9]{3} \"(.+)\".*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[\\w-]{3,255}$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "^[a-zA-Z0-9\\s]{2,11}$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-zA-Z0-9\\s]{2,11}$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[^!<>,;?=+()@\"°{}_$%:]{3,32}$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[^!<>,;?=+()@\"°{}_$%:]{3,32}$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-zA-Z0-9\\s]{3,11}$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-zA-Z0-9\\s]{3,11}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^.{12}[A-F-0-9]{32}", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^.{12}[A-F-0-9]{32}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\d{4}-[0-1]\\d-[0-3]\\d$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\d{4}-[0-1]\\d-[0-3]\\d$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^\\d{4}-[0-1]\\d-[0-3]\\dT\\d{1,2}:[0-5]\\d:[0-5]\\d$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^\\d{4}-[0-1]\\d-[0-3]\\dT\\d{1,2}:[0-5]\\d:[0-5]\\d$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\d{4}-W\\d{2}$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\d{4}-W\\d{2}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\A\\d{4}-\\d{2}-\\d{2}\\z", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\A\\d{4}-\\d{2}-\\d{2}\\z", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^[\\da-fA-F]{8}-[\\da-fA-F]{4}-[\\da-fA-F]{4}-[\\da-fA-F]{4}-[\\da-fA-F]{12}$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^[\\da-fA-F]{8}-[\\da-fA-F]{4}-[\\da-fA-F]{4}-[\\da-fA-F]{4}-[\\da-fA-F]{12}$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^.*?\\.(\\w+)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^.*?\\.(\\w+)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^[ \\t]*confine[ \\t]*:(.*?)[ \\t]*=>[ \\t]*(.*)$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^[ \\t]*confine[ \\t]*:(.*?)[ \\t]*=>[ \\t]*(.*)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[ \\t]*# ?(.*)$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[ \\t]*# ?(.*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^[ \\t]*Puppet::Type.newtype[ \\t]*\\([ \\t]*:(.*?)\\)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^[ \\t]*Puppet::Type.newtype[ \\t]*\\([ \\t]*:(.*?)\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\s*([\"'].*[^\\\\][\"'])\\s*:", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\s*([\"'].*[^\\\\][\"'])\\s*:", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\s*(\\d+\\.\\d+\\.\\d+)\\s+(\\d{4}-\\d{2}-\\d{2})",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^\\s*(\\d+\\.\\d+\\.\\d+)\\s+(\\d{4}-\\d{2}-\\d{2})",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\s*(#[>!#])(.+)$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s*(#[>!#])(.+)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\s*(\\.\\S*)\\s*", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\s*(\\.\\S*)\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\s*(\\S+)\\s*(.*)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\s*(\\S+)\\s*(.*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11361usize,
        id: "b2bb1b50a09ae59e",
        pattern: "^[^:=\"]+:[^:=\"]+=\"[^:=\"]+\"$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/DecayingModelsFormulas/Base.php",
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
        index: 11982usize,
        id: "eea2c9bbf4ea1288",
        pattern: "^\\d+\\.\\d+\\.\\d+\\.\\d+(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/SNMP_util.pm",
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
        index: 12281usize,
        id: "8ea8dd9275c8cd89",
        pattern: "^\\s+private\\s+array\\s+\\$validTlds\\s+=\\s+\\[\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/bin/update_hostname_validator.php",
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
        index: 10409usize,
        id: "5244580ebcb8d140",
        pattern: "^.+\\|[0-9a-f]{40}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 12312usize,
        id: "495e0fb4351d95ac",
        pattern: "^\\w+\\:\\s*(.*?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Contracts/Translation/TranslatorTrait.php",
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
        index: 11290usize,
        id: "f941b209b1f582be",
        pattern: "^[\\w-]+\\.[^ \\*]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/IdentifierQuoter.php",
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
        index: 10403usize,
        id: "217c367f53b0aed0",
        pattern: "^.+ \\(?([0-9]{1,3},[0-9]{1,3},[0-9]{1,3},[0-9]{1,3},[0-9]+,[0-9]+)\\)?.*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/class-ftp-pure.php",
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
        index: 11728usize,
        id: "e1ac0ba66d00b0a9",
        pattern: "^\\(+(.*?(\\(\\))?)\\)+$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/SqlserverSchemaDialect.php",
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
        index: 9063usize,
        id: "044363de672fa180",
        pattern: "^(?:.\\xff){32}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Suricon2018/Detect_Malicious_Communications_Even_Under_TLS.rules",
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
        index: 11586usize,
        id: "4cb56a9b97cdfa25",
        pattern: "^[a-zA-Z]{2,5}\\d?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 11069usize,
        id: "4e137dec7b0da96c",
        pattern: "^[0-9]{3} ([0-9]+).*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/class-ftp.php",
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
        index: 11068usize,
        id: "6c192708e9a106ce",
        pattern: "^[0-9]{3} \"(.+)\".*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/class-ftp.php",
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
        index: 11292usize,
        id: "02ef7c499cc38ef6",
        pattern: "^[\\w-]{3,255}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("Compiled regex exceeds size limit of 10485760 bytes."),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 11517usize,
        id: "28db456f5baf4964",
        pattern: "^[a-zA-Z0-9\\s]{2,11}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/Plivo/PlivoTransport.php",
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
        index: 11319usize,
        id: "4b5e69da36167e0d",
        pattern: "^[^!<>,;?=+()@\"°{}_$%:]{3,32}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11518usize,
        id: "e23ffc49dc6b0dc1",
        pattern: "^[a-zA-Z0-9\\s]{3,11}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/Termii/TermiiTransport.php",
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
        index: 10421usize,
        id: "45c83db1ef3db8f4",
        pattern: "^.{12}[A-F-0-9]{32}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/APT31/apt31.rules",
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
        index: 11995usize,
        id: "7a55ce1e06c8def1",
        pattern: "^\\d{4}-[0-1]\\d-[0-3]\\d$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/DateComparison.php",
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
        index: 11996usize,
        id: "fd9f07a562df8f56",
        pattern: "^\\d{4}-[0-1]\\d-[0-3]\\dT\\d{1,2}:[0-5]\\d:[0-5]\\d$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/DateComparison.php",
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
        index: 11994usize,
        id: "b82e84a287f11b5d",
        pattern: "^\\d{4}-W\\d{2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Data/Validation.php",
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
        index: 7187usize,
        id: "24f951d159f78c4a",
        pattern: "\\A\\d{4}-\\d{2}-\\d{2}\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/feed_tag.rb",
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
        index: 11990usize,
        id: "3cb3013b77e8281d",
        pattern: "^\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-http.php",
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
        index: 11251usize,
        id: "4c05783efea32f08",
        pattern: "^[\\da-fA-F]{8}-[\\da-fA-F]{4}-[\\da-fA-F]{4}-[\\da-fA-F]{4}-[\\da-fA-F]{12}$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Str.php",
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
        index: 10385usize,
        id: "d8318aadb6b718bb",
        pattern: "^.*?\\.(\\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/media.php",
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
        index: 10925usize,
        id: "fdefba07ecadd8e3",
        pattern: "^[ \\t]*confine[ \\t]*:(.*?)[ \\t]*=>[ \\t]*(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 10916usize,
        id: "f5e36836fad15b58",
        pattern: "^[ \\t]*# ?(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 10921usize,
        id: "0e63c2c993989e92",
        pattern: "^[ \\t]*Puppet::Type.newtype[ \\t]*\\([ \\t]*:(.*?)\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 12078usize,
        id: "35d83a24333b938e",
        pattern: "^\\s*([\"'].*[^\\\\][\"'])\\s*:",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-json.php",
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
        index: 12102usize,
        id: "30b5ccebbf258a37",
        pattern: "^\\s*(\\d+\\.\\d+\\.\\d+)\\s+(\\d{4}-\\d{2}-\\d{2})",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 12034usize,
        id: "c5e7953c00770b12",
        pattern: "^\\s*(#[>!#])(.+)$",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 12090usize,
        id: "89cd3ce4be7aeb31",
        pattern: "^\\s*(\\.\\S*)\\s*",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/repl/mod.rs#L189",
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
        index: 12092usize,
        id: "893857fb547f3907",
        pattern: "^\\s*(\\S+)\\s*(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/qual.pm",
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
    fn setup_native_b2bb1b50a09ae59e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2BB1B50A09AE59E,
        GROUP_NAME,
        "count_pcre_pattern_b2bb1b50a09ae59e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2bb1b50a09ae59e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2bb1b50a09ae59e)]
    fn native_b2bb1b50a09ae59e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2bb1b50a09ae59e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2bb1b50a09ae59e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2BB1B50A09AE59E,
        GROUP_NAME,
        "count_rust_pattern_b2bb1b50a09ae59e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2bb1b50a09ae59e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2bb1b50a09ae59e)]
    fn rust_b2bb1b50a09ae59e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2bb1b50a09ae59e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2bb1b50a09ae59e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2BB1B50A09AE59E,
        GROUP_NAME,
        "count_rust_pattern_b2bb1b50a09ae59e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2bb1b50a09ae59e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2bb1b50a09ae59e)]
    fn reference_b2bb1b50a09ae59e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2bb1b50a09ae59e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eea2c9bbf4ea1288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEA2C9BBF4EA1288,
        GROUP_NAME,
        "count_pcre_d_d_d_d_eea2c9bbf4ea1288"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::space_run(args = (8usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::alternating(args = (10usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eea2c9bbf4ea1288)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eea2c9bbf4ea1288)]
    fn native_eea2c9bbf4ea1288(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eea2c9bbf4ea1288"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eea2c9bbf4ea1288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEA2C9BBF4EA1288,
        GROUP_NAME,
        "count_rust_d_d_d_d_eea2c9bbf4ea1288"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eea2c9bbf4ea1288)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eea2c9bbf4ea1288)]
    fn rust_eea2c9bbf4ea1288(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eea2c9bbf4ea1288"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eea2c9bbf4ea1288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEA2C9BBF4EA1288,
        GROUP_NAME,
        "count_rust_d_d_d_d_eea2c9bbf4ea1288"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eea2c9bbf4ea1288)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eea2c9bbf4ea1288)]
    fn reference_eea2c9bbf4ea1288(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eea2c9bbf4ea1288"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ea8dd9275c8cd89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EA8DD9275C8CD89,
        GROUP_NAME,
        "count_pcre_s_private_s_array_8ea8dd9275c8cd89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ea8dd9275c8cd89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ea8dd9275c8cd89)]
    fn native_8ea8dd9275c8cd89(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ea8dd9275c8cd89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ea8dd9275c8cd89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EA8DD9275C8CD89,
        GROUP_NAME,
        "count_rust_s_private_s_array_8ea8dd9275c8cd89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ea8dd9275c8cd89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ea8dd9275c8cd89)]
    fn rust_8ea8dd9275c8cd89(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ea8dd9275c8cd89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ea8dd9275c8cd89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EA8DD9275C8CD89,
        GROUP_NAME,
        "count_rust_s_private_s_array_8ea8dd9275c8cd89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ea8dd9275c8cd89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ea8dd9275c8cd89)]
    fn reference_8ea8dd9275c8cd89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ea8dd9275c8cd89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5244580ebcb8d140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5244580EBCB8D140,
        GROUP_NAME,
        "count_pcre_0_9a_f_40_5244580ebcb8d140"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::space_run(args = (8usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::alternating(args = (10usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5244580ebcb8d140)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5244580ebcb8d140)]
    fn native_5244580ebcb8d140(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5244580ebcb8d140"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5244580ebcb8d140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5244580EBCB8D140,
        GROUP_NAME,
        "count_rust_0_9a_f_40_5244580ebcb8d140"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5244580ebcb8d140)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5244580ebcb8d140)]
    fn rust_5244580ebcb8d140(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5244580ebcb8d140"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5244580ebcb8d140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5244580EBCB8D140,
        GROUP_NAME,
        "count_rust_0_9a_f_40_5244580ebcb8d140"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5244580ebcb8d140)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5244580ebcb8d140)]
    fn reference_5244580ebcb8d140(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5244580ebcb8d140"
        );
        std::hint::black_box(result)
    }
    fn setup_native_495e0fb4351d95ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_495E0FB4351D95AC, GROUP_NAME, "count_pcre_w_s_495e0fb4351d95ac")]
    #[bench::empty(args = (0usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_495e0fb4351d95ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_495e0fb4351d95ac)]
    fn native_495e0fb4351d95ac(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_495e0fb4351d95ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_495e0fb4351d95ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_495E0FB4351D95AC, GROUP_NAME, "count_rust_w_s_495e0fb4351d95ac")]
    #[bench::empty(args = (0usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_495e0fb4351d95ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_495e0fb4351d95ac)]
    fn rust_495e0fb4351d95ac(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_495e0fb4351d95ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_495e0fb4351d95ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_495E0FB4351D95AC,
        GROUP_NAME,
        "count_rust_w_s_495e0fb4351d95ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_495e0fb4351d95ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_495e0fb4351d95ac)]
    fn reference_495e0fb4351d95ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_495e0fb4351d95ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f941b209b1f582be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F941B209B1F582BE, GROUP_NAME, "count_pcre_w_f941b209b1f582be")]
    #[bench::empty(args = (0usize), setup = setup_native_f941b209b1f582be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f941b209b1f582be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f941b209b1f582be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f941b209b1f582be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f941b209b1f582be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f941b209b1f582be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f941b209b1f582be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f941b209b1f582be)]
    #[bench::space_run(args = (8usize), setup = setup_native_f941b209b1f582be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f941b209b1f582be)]
    #[bench::alternating(args = (10usize), setup = setup_native_f941b209b1f582be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f941b209b1f582be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f941b209b1f582be)]
    fn native_f941b209b1f582be(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f941b209b1f582be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f941b209b1f582be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F941B209B1F582BE, GROUP_NAME, "count_rust_w_f941b209b1f582be")]
    #[bench::empty(args = (0usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f941b209b1f582be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f941b209b1f582be)]
    fn rust_f941b209b1f582be(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f941b209b1f582be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f941b209b1f582be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F941B209B1F582BE,
        GROUP_NAME,
        "count_rust_w_f941b209b1f582be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f941b209b1f582be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f941b209b1f582be)]
    fn reference_f941b209b1f582be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f941b209b1f582be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_217c367f53b0aed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_217C367F53B0AED0,
        GROUP_NAME,
        "count_pcre_0_9_1_3_217c367f53b0aed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::space_run(args = (8usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::alternating(args = (10usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_217c367f53b0aed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_217c367f53b0aed0)]
    fn native_217c367f53b0aed0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_217c367f53b0aed0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_217c367f53b0aed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_217C367F53B0AED0,
        GROUP_NAME,
        "count_rust_0_9_1_3_217c367f53b0aed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_217c367f53b0aed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_217c367f53b0aed0)]
    fn rust_217c367f53b0aed0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_217c367f53b0aed0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_217c367f53b0aed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_217C367F53B0AED0,
        GROUP_NAME,
        "count_rust_0_9_1_3_217c367f53b0aed0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_217c367f53b0aed0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_217c367f53b0aed0)]
    fn reference_217c367f53b0aed0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_217c367f53b0aed0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1ac0ba66d00b0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1AC0BA66D00B0A9,
        GROUP_NAME,
        "count_pcre_pattern_e1ac0ba66d00b0a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1ac0ba66d00b0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1ac0ba66d00b0a9)]
    fn native_e1ac0ba66d00b0a9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1ac0ba66d00b0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1ac0ba66d00b0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1AC0BA66D00B0A9,
        GROUP_NAME,
        "count_rust_pattern_e1ac0ba66d00b0a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1ac0ba66d00b0a9)]
    fn rust_e1ac0ba66d00b0a9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1ac0ba66d00b0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1ac0ba66d00b0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1AC0BA66D00B0A9,
        GROUP_NAME,
        "count_rust_pattern_e1ac0ba66d00b0a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1ac0ba66d00b0a9)]
    fn reference_e1ac0ba66d00b0a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1ac0ba66d00b0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_044363de672fa180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_044363DE672FA180,
        GROUP_NAME,
        "count_rust_xff_32_044363de672fa180"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_044363de672fa180)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_044363de672fa180)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_044363de672fa180)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_044363de672fa180)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_044363de672fa180)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_044363de672fa180)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_044363de672fa180)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_044363de672fa180)]
    #[bench::space_run(args = (8usize), setup = setup_rust_044363de672fa180)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_044363de672fa180)]
    #[bench::alternating(args = (10usize), setup = setup_rust_044363de672fa180)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_044363de672fa180)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_044363de672fa180)]
    fn rust_044363de672fa180(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_044363de672fa180"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_044363de672fa180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_044363DE672FA180,
        GROUP_NAME,
        "count_rust_xff_32_044363de672fa180"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_044363de672fa180)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_044363de672fa180)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_044363de672fa180)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_044363de672fa180)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_044363de672fa180)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_044363de672fa180)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_044363de672fa180)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_044363de672fa180)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_044363de672fa180)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_044363de672fa180)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_044363de672fa180)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_044363de672fa180)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_044363de672fa180)]
    fn reference_044363de672fa180(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_044363de672fa180"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cb56a9b97cdfa25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CB56A9B97CDFA25,
        GROUP_NAME,
        "count_pcre_a_za_z_2_4cb56a9b97cdfa25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cb56a9b97cdfa25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cb56a9b97cdfa25)]
    fn native_4cb56a9b97cdfa25(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cb56a9b97cdfa25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cb56a9b97cdfa25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CB56A9B97CDFA25,
        GROUP_NAME,
        "count_rust_a_za_z_2_4cb56a9b97cdfa25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cb56a9b97cdfa25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cb56a9b97cdfa25)]
    fn rust_4cb56a9b97cdfa25(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cb56a9b97cdfa25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cb56a9b97cdfa25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CB56A9B97CDFA25,
        GROUP_NAME,
        "count_rust_a_za_z_2_4cb56a9b97cdfa25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cb56a9b97cdfa25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cb56a9b97cdfa25)]
    fn reference_4cb56a9b97cdfa25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cb56a9b97cdfa25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e137dec7b0da96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E137DEC7B0DA96C,
        GROUP_NAME,
        "count_pcre_0_9_3_0_4e137dec7b0da96c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e137dec7b0da96c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e137dec7b0da96c)]
    fn native_4e137dec7b0da96c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e137dec7b0da96c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e137dec7b0da96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E137DEC7B0DA96C,
        GROUP_NAME,
        "count_rust_0_9_3_0_4e137dec7b0da96c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e137dec7b0da96c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e137dec7b0da96c)]
    fn rust_4e137dec7b0da96c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e137dec7b0da96c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e137dec7b0da96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E137DEC7B0DA96C,
        GROUP_NAME,
        "count_rust_0_9_3_0_4e137dec7b0da96c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e137dec7b0da96c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e137dec7b0da96c)]
    fn reference_4e137dec7b0da96c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e137dec7b0da96c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c192708e9a106ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C192708E9A106CE,
        GROUP_NAME,
        "count_pcre_0_9_3_6c192708e9a106ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c192708e9a106ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c192708e9a106ce)]
    fn native_6c192708e9a106ce(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c192708e9a106ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c192708e9a106ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6C192708E9A106CE, GROUP_NAME, "count_rust_0_9_3_6c192708e9a106ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c192708e9a106ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c192708e9a106ce)]
    fn rust_6c192708e9a106ce(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c192708e9a106ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c192708e9a106ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C192708E9A106CE,
        GROUP_NAME,
        "count_rust_0_9_3_6c192708e9a106ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c192708e9a106ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c192708e9a106ce)]
    fn reference_6c192708e9a106ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c192708e9a106ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02ef7c499cc38ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02EF7C499CC38EF6,
        GROUP_NAME,
        "count_pcre_w_3_255_02ef7c499cc38ef6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::space_run(args = (8usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::alternating(args = (10usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02ef7c499cc38ef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02ef7c499cc38ef6)]
    fn native_02ef7c499cc38ef6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02ef7c499cc38ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28db456f5baf4964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28DB456F5BAF4964,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_28db456f5baf4964"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28db456f5baf4964)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28db456f5baf4964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28db456f5baf4964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28db456f5baf4964)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28db456f5baf4964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28db456f5baf4964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28db456f5baf4964)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28db456f5baf4964)]
    #[bench::space_run(args = (8usize), setup = setup_native_28db456f5baf4964)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28db456f5baf4964)]
    #[bench::alternating(args = (10usize), setup = setup_native_28db456f5baf4964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28db456f5baf4964)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28db456f5baf4964)]
    fn native_28db456f5baf4964(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28db456f5baf4964"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28db456f5baf4964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28DB456F5BAF4964,
        GROUP_NAME,
        "count_rust_a_za_z0_9_28db456f5baf4964"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28db456f5baf4964)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28db456f5baf4964)]
    fn rust_28db456f5baf4964(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28db456f5baf4964"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28db456f5baf4964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28DB456F5BAF4964,
        GROUP_NAME,
        "count_rust_a_za_z0_9_28db456f5baf4964"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28db456f5baf4964)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28db456f5baf4964)]
    fn reference_28db456f5baf4964(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28db456f5baf4964"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b5e69da36167e0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B5E69DA36167E0D,
        GROUP_NAME,
        "count_pcre_3_32_4b5e69da36167e0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b5e69da36167e0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b5e69da36167e0d)]
    fn native_4b5e69da36167e0d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b5e69da36167e0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b5e69da36167e0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4B5E69DA36167E0D, GROUP_NAME, "count_rust_3_32_4b5e69da36167e0d")]
    #[bench::empty(args = (0usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b5e69da36167e0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b5e69da36167e0d)]
    fn rust_4b5e69da36167e0d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b5e69da36167e0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b5e69da36167e0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B5E69DA36167E0D,
        GROUP_NAME,
        "count_rust_3_32_4b5e69da36167e0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b5e69da36167e0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b5e69da36167e0d)]
    fn reference_4b5e69da36167e0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b5e69da36167e0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e23ffc49dc6b0dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E23FFC49DC6B0DC1,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_e23ffc49dc6b0dc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e23ffc49dc6b0dc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e23ffc49dc6b0dc1)]
    fn native_e23ffc49dc6b0dc1(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e23ffc49dc6b0dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e23ffc49dc6b0dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E23FFC49DC6B0DC1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e23ffc49dc6b0dc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e23ffc49dc6b0dc1)]
    fn rust_e23ffc49dc6b0dc1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e23ffc49dc6b0dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e23ffc49dc6b0dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E23FFC49DC6B0DC1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e23ffc49dc6b0dc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e23ffc49dc6b0dc1)]
    fn reference_e23ffc49dc6b0dc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e23ffc49dc6b0dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45c83db1ef3db8f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45C83DB1EF3DB8F4,
        GROUP_NAME,
        "count_rust_12_a_f_0_45c83db1ef3db8f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45c83db1ef3db8f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45c83db1ef3db8f4)]
    fn rust_45c83db1ef3db8f4(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45c83db1ef3db8f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45c83db1ef3db8f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45C83DB1EF3DB8F4,
        GROUP_NAME,
        "count_rust_12_a_f_0_45c83db1ef3db8f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45c83db1ef3db8f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45c83db1ef3db8f4)]
    fn reference_45c83db1ef3db8f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45c83db1ef3db8f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a55ce1e06c8def1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A55CE1E06C8DEF1,
        GROUP_NAME,
        "count_pcre_d_4_0_1_7a55ce1e06c8def1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a55ce1e06c8def1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a55ce1e06c8def1)]
    fn native_7a55ce1e06c8def1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a55ce1e06c8def1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a55ce1e06c8def1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A55CE1E06C8DEF1,
        GROUP_NAME,
        "count_rust_d_4_0_1_7a55ce1e06c8def1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a55ce1e06c8def1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a55ce1e06c8def1)]
    fn rust_7a55ce1e06c8def1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a55ce1e06c8def1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a55ce1e06c8def1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A55CE1E06C8DEF1,
        GROUP_NAME,
        "count_rust_d_4_0_1_7a55ce1e06c8def1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a55ce1e06c8def1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a55ce1e06c8def1)]
    fn reference_7a55ce1e06c8def1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a55ce1e06c8def1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd9f07a562df8f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD9F07A562DF8F56,
        GROUP_NAME,
        "count_pcre_d_4_0_1_fd9f07a562df8f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd9f07a562df8f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd9f07a562df8f56)]
    fn native_fd9f07a562df8f56(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd9f07a562df8f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd9f07a562df8f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD9F07A562DF8F56,
        GROUP_NAME,
        "count_rust_d_4_0_1_fd9f07a562df8f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd9f07a562df8f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd9f07a562df8f56)]
    fn rust_fd9f07a562df8f56(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd9f07a562df8f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd9f07a562df8f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD9F07A562DF8F56,
        GROUP_NAME,
        "count_rust_d_4_0_1_fd9f07a562df8f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd9f07a562df8f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd9f07a562df8f56)]
    fn reference_fd9f07a562df8f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd9f07a562df8f56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b82e84a287f11b5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B82E84A287F11B5D,
        GROUP_NAME,
        "count_pcre_d_4_w_d_b82e84a287f11b5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b82e84a287f11b5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b82e84a287f11b5d)]
    fn native_b82e84a287f11b5d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b82e84a287f11b5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b82e84a287f11b5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B82E84A287F11B5D,
        GROUP_NAME,
        "count_rust_d_4_w_d_b82e84a287f11b5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b82e84a287f11b5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b82e84a287f11b5d)]
    fn rust_b82e84a287f11b5d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b82e84a287f11b5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b82e84a287f11b5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B82E84A287F11B5D,
        GROUP_NAME,
        "count_rust_d_4_w_d_b82e84a287f11b5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b82e84a287f11b5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b82e84a287f11b5d)]
    fn reference_b82e84a287f11b5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b82e84a287f11b5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24f951d159f78c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24F951D159F78C4A,
        GROUP_NAME,
        "count_rust_a_d_4_d_24f951d159f78c4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24f951d159f78c4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24f951d159f78c4a)]
    fn rust_24f951d159f78c4a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24f951d159f78c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24f951d159f78c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24F951D159F78C4A,
        GROUP_NAME,
        "count_rust_a_d_4_d_24f951d159f78c4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24f951d159f78c4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24f951d159f78c4a)]
    fn reference_24f951d159f78c4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24f951d159f78c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3cb3013b77e8281d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CB3013B77E8281D,
        GROUP_NAME,
        "count_pcre_d_1_3_d_3cb3013b77e8281d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3cb3013b77e8281d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3cb3013b77e8281d)]
    fn native_3cb3013b77e8281d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3cb3013b77e8281d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cb3013b77e8281d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CB3013B77E8281D,
        GROUP_NAME,
        "count_rust_d_1_3_d_3cb3013b77e8281d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cb3013b77e8281d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cb3013b77e8281d)]
    fn rust_3cb3013b77e8281d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cb3013b77e8281d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cb3013b77e8281d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CB3013B77E8281D,
        GROUP_NAME,
        "count_rust_d_1_3_d_3cb3013b77e8281d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cb3013b77e8281d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cb3013b77e8281d)]
    fn reference_3cb3013b77e8281d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cb3013b77e8281d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c05783efea32f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C05783EFEA32F08,
        GROUP_NAME,
        "count_pcre_da_fa_f_8_4c05783efea32f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c05783efea32f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c05783efea32f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c05783efea32f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c05783efea32f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c05783efea32f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c05783efea32f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c05783efea32f08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c05783efea32f08)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c05783efea32f08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c05783efea32f08)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c05783efea32f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c05783efea32f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c05783efea32f08)]
    fn native_4c05783efea32f08(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c05783efea32f08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c05783efea32f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C05783EFEA32F08,
        GROUP_NAME,
        "count_rust_da_fa_f_8_4c05783efea32f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c05783efea32f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c05783efea32f08)]
    fn rust_4c05783efea32f08(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c05783efea32f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c05783efea32f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C05783EFEA32F08,
        GROUP_NAME,
        "count_rust_da_fa_f_8_4c05783efea32f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c05783efea32f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c05783efea32f08)]
    fn reference_4c05783efea32f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c05783efea32f08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8318aadb6b718bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D8318AADB6B718BB, GROUP_NAME, "count_pcre_w_d8318aadb6b718bb")]
    #[bench::empty(args = (0usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8318aadb6b718bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8318aadb6b718bb)]
    fn native_d8318aadb6b718bb(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8318aadb6b718bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8318aadb6b718bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8318AADB6B718BB, GROUP_NAME, "count_rust_w_d8318aadb6b718bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8318aadb6b718bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8318aadb6b718bb)]
    fn rust_d8318aadb6b718bb(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8318aadb6b718bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8318aadb6b718bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8318AADB6B718BB,
        GROUP_NAME,
        "count_rust_w_d8318aadb6b718bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8318aadb6b718bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8318aadb6b718bb)]
    fn reference_d8318aadb6b718bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8318aadb6b718bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fdefba07ecadd8e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDEFBA07ECADD8E3,
        GROUP_NAME,
        "count_pcre_t_confine_t_t_fdefba07ecadd8e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fdefba07ecadd8e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fdefba07ecadd8e3)]
    fn native_fdefba07ecadd8e3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fdefba07ecadd8e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdefba07ecadd8e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDEFBA07ECADD8E3,
        GROUP_NAME,
        "count_rust_t_confine_t_t_fdefba07ecadd8e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdefba07ecadd8e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdefba07ecadd8e3)]
    fn rust_fdefba07ecadd8e3(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdefba07ecadd8e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdefba07ecadd8e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDEFBA07ECADD8E3,
        GROUP_NAME,
        "count_rust_t_confine_t_t_fdefba07ecadd8e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdefba07ecadd8e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdefba07ecadd8e3)]
    fn reference_fdefba07ecadd8e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdefba07ecadd8e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5e36836fad15b58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F5E36836FAD15B58, GROUP_NAME, "count_pcre_t_f5e36836fad15b58")]
    #[bench::empty(args = (0usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5e36836fad15b58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5e36836fad15b58)]
    fn native_f5e36836fad15b58(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5e36836fad15b58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5e36836fad15b58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F5E36836FAD15B58, GROUP_NAME, "count_rust_t_f5e36836fad15b58")]
    #[bench::empty(args = (0usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5e36836fad15b58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5e36836fad15b58)]
    fn rust_f5e36836fad15b58(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5e36836fad15b58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5e36836fad15b58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5E36836FAD15B58,
        GROUP_NAME,
        "count_rust_t_f5e36836fad15b58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5e36836fad15b58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5e36836fad15b58)]
    fn reference_f5e36836fad15b58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5e36836fad15b58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e63c2c993989e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E63C2C993989E92,
        GROUP_NAME,
        "count_pcre_t_puppet_type_newtype_0e63c2c993989e92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e63c2c993989e92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e63c2c993989e92)]
    fn native_0e63c2c993989e92(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e63c2c993989e92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e63c2c993989e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E63C2C993989E92,
        GROUP_NAME,
        "count_rust_t_puppet_type_newtype_0e63c2c993989e92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e63c2c993989e92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e63c2c993989e92)]
    fn rust_0e63c2c993989e92(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e63c2c993989e92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e63c2c993989e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E63C2C993989E92,
        GROUP_NAME,
        "count_rust_t_puppet_type_newtype_0e63c2c993989e92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e63c2c993989e92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e63c2c993989e92)]
    fn reference_0e63c2c993989e92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e63c2c993989e92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35d83a24333b938e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_35D83A24333B938E, GROUP_NAME, "count_pcre_s_s_35d83a24333b938e")]
    #[bench::empty(args = (0usize), setup = setup_native_35d83a24333b938e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35d83a24333b938e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35d83a24333b938e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35d83a24333b938e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35d83a24333b938e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35d83a24333b938e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35d83a24333b938e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35d83a24333b938e)]
    #[bench::space_run(args = (8usize), setup = setup_native_35d83a24333b938e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35d83a24333b938e)]
    #[bench::alternating(args = (10usize), setup = setup_native_35d83a24333b938e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35d83a24333b938e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35d83a24333b938e)]
    fn native_35d83a24333b938e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35d83a24333b938e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35d83a24333b938e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_35D83A24333B938E, GROUP_NAME, "count_rust_s_s_35d83a24333b938e")]
    #[bench::empty(args = (0usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35d83a24333b938e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35d83a24333b938e)]
    fn rust_35d83a24333b938e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35d83a24333b938e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35d83a24333b938e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35D83A24333B938E,
        GROUP_NAME,
        "count_rust_s_s_35d83a24333b938e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35d83a24333b938e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35d83a24333b938e)]
    fn reference_35d83a24333b938e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35d83a24333b938e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30b5ccebbf258a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30B5CCEBBF258A37,
        GROUP_NAME,
        "count_pcre_s_d_d_d_30b5ccebbf258a37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::space_run(args = (8usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::alternating(args = (10usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30b5ccebbf258a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30b5ccebbf258a37)]
    fn native_30b5ccebbf258a37(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30b5ccebbf258a37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30b5ccebbf258a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30B5CCEBBF258A37,
        GROUP_NAME,
        "count_rust_s_d_d_d_30b5ccebbf258a37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30b5ccebbf258a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30b5ccebbf258a37)]
    fn rust_30b5ccebbf258a37(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30b5ccebbf258a37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30b5ccebbf258a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30B5CCEBBF258A37,
        GROUP_NAME,
        "count_rust_s_d_d_d_30b5ccebbf258a37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30b5ccebbf258a37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30b5ccebbf258a37)]
    fn reference_30b5ccebbf258a37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30b5ccebbf258a37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5e7953c00770b12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C5E7953C00770B12, GROUP_NAME, "count_pcre_s_c5e7953c00770b12")]
    #[bench::empty(args = (0usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5e7953c00770b12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5e7953c00770b12)]
    fn native_c5e7953c00770b12(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5e7953c00770b12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5e7953c00770b12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C5E7953C00770B12, GROUP_NAME, "count_rust_s_c5e7953c00770b12")]
    #[bench::empty(args = (0usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5e7953c00770b12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5e7953c00770b12)]
    fn rust_c5e7953c00770b12(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5e7953c00770b12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5e7953c00770b12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5E7953C00770B12,
        GROUP_NAME,
        "count_rust_s_c5e7953c00770b12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5e7953c00770b12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5e7953c00770b12)]
    fn reference_c5e7953c00770b12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5e7953c00770b12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89cd3ce4be7aeb31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_89CD3CE4BE7AEB31, GROUP_NAME, "count_rust_s_s_s_89cd3ce4be7aeb31")]
    #[bench::empty(args = (0usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89cd3ce4be7aeb31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89cd3ce4be7aeb31)]
    fn rust_89cd3ce4be7aeb31(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89cd3ce4be7aeb31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89cd3ce4be7aeb31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89CD3CE4BE7AEB31,
        GROUP_NAME,
        "count_rust_s_s_s_89cd3ce4be7aeb31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89cd3ce4be7aeb31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89cd3ce4be7aeb31)]
    fn reference_89cd3ce4be7aeb31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89cd3ce4be7aeb31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_893857fb547f3907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_893857FB547F3907, GROUP_NAME, "count_rust_s_s_s_893857fb547f3907")]
    #[bench::empty(args = (0usize), setup = setup_rust_893857fb547f3907)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_893857fb547f3907)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_893857fb547f3907)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_893857fb547f3907)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_893857fb547f3907)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_893857fb547f3907)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_893857fb547f3907)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_893857fb547f3907)]
    #[bench::space_run(args = (8usize), setup = setup_rust_893857fb547f3907)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_893857fb547f3907)]
    #[bench::alternating(args = (10usize), setup = setup_rust_893857fb547f3907)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_893857fb547f3907)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_893857fb547f3907)]
    fn rust_893857fb547f3907(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_893857fb547f3907"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_893857fb547f3907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_893857FB547F3907,
        GROUP_NAME,
        "count_rust_s_s_s_893857fb547f3907"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_893857fb547f3907)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_893857fb547f3907)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_893857fb547f3907)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_893857fb547f3907)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_893857fb547f3907)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_893857fb547f3907)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_893857fb547f3907)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_893857fb547f3907)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_893857fb547f3907)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_893857fb547f3907)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_893857fb547f3907)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_893857fb547f3907)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_893857fb547f3907)]
    fn reference_893857fb547f3907(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_893857fb547f3907"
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
                criterion::BenchmarkId::new(NATIVE_B2BB1B50A09AE59E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2bb1b50a09ae59e(regime);
                    bencher.iter(|| native_b2bb1b50a09ae59e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2BB1B50A09AE59E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2bb1b50a09ae59e(regime);
                    bencher.iter(|| rust_b2bb1b50a09ae59e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2BB1B50A09AE59E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2bb1b50a09ae59e(regime);
                    bencher.iter(|| reference_b2bb1b50a09ae59e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEA2C9BBF4EA1288.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eea2c9bbf4ea1288(regime);
                    bencher.iter(|| native_eea2c9bbf4ea1288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEA2C9BBF4EA1288.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eea2c9bbf4ea1288(regime);
                    bencher.iter(|| rust_eea2c9bbf4ea1288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEA2C9BBF4EA1288.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eea2c9bbf4ea1288(regime);
                    bencher.iter(|| reference_eea2c9bbf4ea1288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EA8DD9275C8CD89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ea8dd9275c8cd89(regime);
                    bencher.iter(|| native_8ea8dd9275c8cd89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EA8DD9275C8CD89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ea8dd9275c8cd89(regime);
                    bencher.iter(|| rust_8ea8dd9275c8cd89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EA8DD9275C8CD89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ea8dd9275c8cd89(regime);
                    bencher.iter(|| reference_8ea8dd9275c8cd89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5244580EBCB8D140.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5244580ebcb8d140(regime);
                    bencher.iter(|| native_5244580ebcb8d140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5244580EBCB8D140.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5244580ebcb8d140(regime);
                    bencher.iter(|| rust_5244580ebcb8d140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5244580EBCB8D140.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5244580ebcb8d140(regime);
                    bencher.iter(|| reference_5244580ebcb8d140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_495E0FB4351D95AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_495e0fb4351d95ac(regime);
                    bencher.iter(|| native_495e0fb4351d95ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_495E0FB4351D95AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_495e0fb4351d95ac(regime);
                    bencher.iter(|| rust_495e0fb4351d95ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_495E0FB4351D95AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_495e0fb4351d95ac(regime);
                    bencher.iter(|| reference_495e0fb4351d95ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F941B209B1F582BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f941b209b1f582be(regime);
                    bencher.iter(|| native_f941b209b1f582be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F941B209B1F582BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f941b209b1f582be(regime);
                    bencher.iter(|| rust_f941b209b1f582be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F941B209B1F582BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f941b209b1f582be(regime);
                    bencher.iter(|| reference_f941b209b1f582be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_217C367F53B0AED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_217c367f53b0aed0(regime);
                    bencher.iter(|| native_217c367f53b0aed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_217C367F53B0AED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_217c367f53b0aed0(regime);
                    bencher.iter(|| rust_217c367f53b0aed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_217C367F53B0AED0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_217c367f53b0aed0(regime);
                    bencher.iter(|| reference_217c367f53b0aed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1AC0BA66D00B0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1ac0ba66d00b0a9(regime);
                    bencher.iter(|| native_e1ac0ba66d00b0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1AC0BA66D00B0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1ac0ba66d00b0a9(regime);
                    bencher.iter(|| rust_e1ac0ba66d00b0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1AC0BA66D00B0A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1ac0ba66d00b0a9(regime);
                    bencher.iter(|| reference_e1ac0ba66d00b0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_044363DE672FA180.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_044363de672fa180(regime);
                    bencher.iter(|| rust_044363de672fa180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_044363DE672FA180.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_044363de672fa180(regime);
                    bencher.iter(|| reference_044363de672fa180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CB56A9B97CDFA25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cb56a9b97cdfa25(regime);
                    bencher.iter(|| native_4cb56a9b97cdfa25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CB56A9B97CDFA25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cb56a9b97cdfa25(regime);
                    bencher.iter(|| rust_4cb56a9b97cdfa25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CB56A9B97CDFA25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cb56a9b97cdfa25(regime);
                    bencher.iter(|| reference_4cb56a9b97cdfa25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E137DEC7B0DA96C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e137dec7b0da96c(regime);
                    bencher.iter(|| native_4e137dec7b0da96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E137DEC7B0DA96C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e137dec7b0da96c(regime);
                    bencher.iter(|| rust_4e137dec7b0da96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E137DEC7B0DA96C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e137dec7b0da96c(regime);
                    bencher.iter(|| reference_4e137dec7b0da96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C192708E9A106CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c192708e9a106ce(regime);
                    bencher.iter(|| native_6c192708e9a106ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C192708E9A106CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c192708e9a106ce(regime);
                    bencher.iter(|| rust_6c192708e9a106ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C192708E9A106CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c192708e9a106ce(regime);
                    bencher.iter(|| reference_6c192708e9a106ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02EF7C499CC38EF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02ef7c499cc38ef6(regime);
                    bencher.iter(|| native_02ef7c499cc38ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28DB456F5BAF4964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28db456f5baf4964(regime);
                    bencher.iter(|| native_28db456f5baf4964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28DB456F5BAF4964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28db456f5baf4964(regime);
                    bencher.iter(|| rust_28db456f5baf4964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28DB456F5BAF4964.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28db456f5baf4964(regime);
                    bencher.iter(|| reference_28db456f5baf4964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B5E69DA36167E0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b5e69da36167e0d(regime);
                    bencher.iter(|| native_4b5e69da36167e0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B5E69DA36167E0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b5e69da36167e0d(regime);
                    bencher.iter(|| rust_4b5e69da36167e0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B5E69DA36167E0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b5e69da36167e0d(regime);
                    bencher.iter(|| reference_4b5e69da36167e0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E23FFC49DC6B0DC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e23ffc49dc6b0dc1(regime);
                    bencher.iter(|| native_e23ffc49dc6b0dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E23FFC49DC6B0DC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e23ffc49dc6b0dc1(regime);
                    bencher.iter(|| rust_e23ffc49dc6b0dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E23FFC49DC6B0DC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e23ffc49dc6b0dc1(regime);
                    bencher.iter(|| reference_e23ffc49dc6b0dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45C83DB1EF3DB8F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45c83db1ef3db8f4(regime);
                    bencher.iter(|| rust_45c83db1ef3db8f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45C83DB1EF3DB8F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45c83db1ef3db8f4(regime);
                    bencher.iter(|| reference_45c83db1ef3db8f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A55CE1E06C8DEF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a55ce1e06c8def1(regime);
                    bencher.iter(|| native_7a55ce1e06c8def1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A55CE1E06C8DEF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a55ce1e06c8def1(regime);
                    bencher.iter(|| rust_7a55ce1e06c8def1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A55CE1E06C8DEF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a55ce1e06c8def1(regime);
                    bencher.iter(|| reference_7a55ce1e06c8def1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD9F07A562DF8F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd9f07a562df8f56(regime);
                    bencher.iter(|| native_fd9f07a562df8f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD9F07A562DF8F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd9f07a562df8f56(regime);
                    bencher.iter(|| rust_fd9f07a562df8f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD9F07A562DF8F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd9f07a562df8f56(regime);
                    bencher.iter(|| reference_fd9f07a562df8f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B82E84A287F11B5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b82e84a287f11b5d(regime);
                    bencher.iter(|| native_b82e84a287f11b5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B82E84A287F11B5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b82e84a287f11b5d(regime);
                    bencher.iter(|| rust_b82e84a287f11b5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B82E84A287F11B5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b82e84a287f11b5d(regime);
                    bencher.iter(|| reference_b82e84a287f11b5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24F951D159F78C4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24f951d159f78c4a(regime);
                    bencher.iter(|| rust_24f951d159f78c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24F951D159F78C4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24f951d159f78c4a(regime);
                    bencher.iter(|| reference_24f951d159f78c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CB3013B77E8281D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3cb3013b77e8281d(regime);
                    bencher.iter(|| native_3cb3013b77e8281d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CB3013B77E8281D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cb3013b77e8281d(regime);
                    bencher.iter(|| rust_3cb3013b77e8281d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CB3013B77E8281D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cb3013b77e8281d(regime);
                    bencher.iter(|| reference_3cb3013b77e8281d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C05783EFEA32F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c05783efea32f08(regime);
                    bencher.iter(|| native_4c05783efea32f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C05783EFEA32F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c05783efea32f08(regime);
                    bencher.iter(|| rust_4c05783efea32f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C05783EFEA32F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c05783efea32f08(regime);
                    bencher.iter(|| reference_4c05783efea32f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8318AADB6B718BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8318aadb6b718bb(regime);
                    bencher.iter(|| native_d8318aadb6b718bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8318AADB6B718BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8318aadb6b718bb(regime);
                    bencher.iter(|| rust_d8318aadb6b718bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8318AADB6B718BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8318aadb6b718bb(regime);
                    bencher.iter(|| reference_d8318aadb6b718bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDEFBA07ECADD8E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fdefba07ecadd8e3(regime);
                    bencher.iter(|| native_fdefba07ecadd8e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDEFBA07ECADD8E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdefba07ecadd8e3(regime);
                    bencher.iter(|| rust_fdefba07ecadd8e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDEFBA07ECADD8E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdefba07ecadd8e3(regime);
                    bencher.iter(|| reference_fdefba07ecadd8e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5E36836FAD15B58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5e36836fad15b58(regime);
                    bencher.iter(|| native_f5e36836fad15b58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5E36836FAD15B58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5e36836fad15b58(regime);
                    bencher.iter(|| rust_f5e36836fad15b58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5E36836FAD15B58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5e36836fad15b58(regime);
                    bencher.iter(|| reference_f5e36836fad15b58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E63C2C993989E92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e63c2c993989e92(regime);
                    bencher.iter(|| native_0e63c2c993989e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E63C2C993989E92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e63c2c993989e92(regime);
                    bencher.iter(|| rust_0e63c2c993989e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E63C2C993989E92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e63c2c993989e92(regime);
                    bencher.iter(|| reference_0e63c2c993989e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35D83A24333B938E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35d83a24333b938e(regime);
                    bencher.iter(|| native_35d83a24333b938e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35D83A24333B938E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35d83a24333b938e(regime);
                    bencher.iter(|| rust_35d83a24333b938e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35D83A24333B938E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35d83a24333b938e(regime);
                    bencher.iter(|| reference_35d83a24333b938e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30B5CCEBBF258A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30b5ccebbf258a37(regime);
                    bencher.iter(|| native_30b5ccebbf258a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30B5CCEBBF258A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30b5ccebbf258a37(regime);
                    bencher.iter(|| rust_30b5ccebbf258a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30B5CCEBBF258A37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30b5ccebbf258a37(regime);
                    bencher.iter(|| reference_30b5ccebbf258a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5E7953C00770B12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5e7953c00770b12(regime);
                    bencher.iter(|| native_c5e7953c00770b12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5E7953C00770B12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5e7953c00770b12(regime);
                    bencher.iter(|| rust_c5e7953c00770b12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5E7953C00770B12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5e7953c00770b12(regime);
                    bencher.iter(|| reference_c5e7953c00770b12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89CD3CE4BE7AEB31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89cd3ce4be7aeb31(regime);
                    bencher.iter(|| rust_89cd3ce4be7aeb31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89CD3CE4BE7AEB31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89cd3ce4be7aeb31(regime);
                    bencher.iter(|| reference_89cd3ce4be7aeb31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_893857FB547F3907.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_893857fb547f3907(regime);
                    bencher.iter(|| rust_893857fb547f3907(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_893857FB547F3907.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_893857fb547f3907(regime);
                    bencher.iter(|| reference_893857fb547f3907(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B2BB1B50A09AE59E , RUST_B2BB1B50A09AE59E , REFERENCE_B2BB1B50A09AE59E , NATIVE_EEA2C9BBF4EA1288 , RUST_EEA2C9BBF4EA1288 , REFERENCE_EEA2C9BBF4EA1288 , NATIVE_8EA8DD9275C8CD89 , RUST_8EA8DD9275C8CD89 , REFERENCE_8EA8DD9275C8CD89 , NATIVE_5244580EBCB8D140 , RUST_5244580EBCB8D140 , REFERENCE_5244580EBCB8D140 , NATIVE_495E0FB4351D95AC , RUST_495E0FB4351D95AC , REFERENCE_495E0FB4351D95AC , NATIVE_F941B209B1F582BE , RUST_F941B209B1F582BE , REFERENCE_F941B209B1F582BE , NATIVE_217C367F53B0AED0 , RUST_217C367F53B0AED0 , REFERENCE_217C367F53B0AED0 , NATIVE_E1AC0BA66D00B0A9 , RUST_E1AC0BA66D00B0A9 , REFERENCE_E1AC0BA66D00B0A9 , RUST_044363DE672FA180 , REFERENCE_044363DE672FA180 , NATIVE_4CB56A9B97CDFA25 , RUST_4CB56A9B97CDFA25 , REFERENCE_4CB56A9B97CDFA25 , NATIVE_4E137DEC7B0DA96C , RUST_4E137DEC7B0DA96C , REFERENCE_4E137DEC7B0DA96C , NATIVE_6C192708E9A106CE , RUST_6C192708E9A106CE , REFERENCE_6C192708E9A106CE , NATIVE_02EF7C499CC38EF6 , NATIVE_28DB456F5BAF4964 , RUST_28DB456F5BAF4964 , REFERENCE_28DB456F5BAF4964 , NATIVE_4B5E69DA36167E0D , RUST_4B5E69DA36167E0D , REFERENCE_4B5E69DA36167E0D , NATIVE_E23FFC49DC6B0DC1 , RUST_E23FFC49DC6B0DC1 , REFERENCE_E23FFC49DC6B0DC1 , RUST_45C83DB1EF3DB8F4 , REFERENCE_45C83DB1EF3DB8F4 , NATIVE_7A55CE1E06C8DEF1 , RUST_7A55CE1E06C8DEF1 , REFERENCE_7A55CE1E06C8DEF1 , NATIVE_FD9F07A562DF8F56 , RUST_FD9F07A562DF8F56 , REFERENCE_FD9F07A562DF8F56 , NATIVE_B82E84A287F11B5D , RUST_B82E84A287F11B5D , REFERENCE_B82E84A287F11B5D , RUST_24F951D159F78C4A , REFERENCE_24F951D159F78C4A , NATIVE_3CB3013B77E8281D , RUST_3CB3013B77E8281D , REFERENCE_3CB3013B77E8281D , NATIVE_4C05783EFEA32F08 , RUST_4C05783EFEA32F08 , REFERENCE_4C05783EFEA32F08 , NATIVE_D8318AADB6B718BB , RUST_D8318AADB6B718BB , REFERENCE_D8318AADB6B718BB , NATIVE_FDEFBA07ECADD8E3 , RUST_FDEFBA07ECADD8E3 , REFERENCE_FDEFBA07ECADD8E3 , NATIVE_F5E36836FAD15B58 , RUST_F5E36836FAD15B58 , REFERENCE_F5E36836FAD15B58 , NATIVE_0E63C2C993989E92 , RUST_0E63C2C993989E92 , REFERENCE_0E63C2C993989E92 , NATIVE_35D83A24333B938E , RUST_35D83A24333B938E , REFERENCE_35D83A24333B938E , NATIVE_30B5CCEBBF258A37 , RUST_30B5CCEBBF258A37 , REFERENCE_30B5CCEBBF258A37 , NATIVE_C5E7953C00770B12 , RUST_C5E7953C00770B12 , REFERENCE_C5E7953C00770B12 , RUST_89CD3CE4BE7AEB31 , REFERENCE_89CD3CE4BE7AEB31 , RUST_893857FB547F3907 , REFERENCE_893857FB547F3907] , } , } ,);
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
