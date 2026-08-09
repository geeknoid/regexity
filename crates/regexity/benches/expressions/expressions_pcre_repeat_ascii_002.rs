//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_002";
regexity::regex!(Native0, "\\@\\@([A-Z][A-Z0-9_]*)\\@\\@", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\@\\@([A-Z][A-Z0-9_]*)\\@\\@", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "&amp;([A-Za-z][A-Za-z0-9]*;)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "&amp;([A-Za-z][A-Za-z0-9]*;)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Mozilla/([0-9]\\.[0-9]{1,2})", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Mozilla/([0-9]\\.[0-9]{1,2})", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "&amp;#([0-9]+;)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "&amp;#([0-9]+;)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "&amp;([A-Za-z]{2,8}[0-9]{0,2});", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "&amp;([A-Za-z]{2,8}[0-9]{0,2});", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "&amp;#(0*[1-9][0-9]{0,6});", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "&amp;#(0*[1-9][0-9]{0,6});", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "Nokia(N[0-9]+)([A-Za-z_\\-][A-Za-z0-9_\\-]*)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "Nokia(N[0-9]+)([A-Za-z_\\-][A-Za-z0-9_\\-]*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\$(__[a-z0-9_\\-]+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\$(__[a-z0-9_\\-]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "Opera(/| )([0-9]\\.[0-9]{1,2})", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "Opera(/| )([0-9]\\.[0-9]{1,2})", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "user(,|:)(a,)?password@host \\-\\-> %s(,|:)(b,)?%s@%s\\n",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "user(,|:)(a,)?password@host \\-\\-> %s(,|:)(b,)?%s@%s\\n",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "Attribute \\(([0-9]+?)\\)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "Attribute \\(([0-9]+?)\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Event \\(([0-9]+?)\\)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Event \\(([0-9]+?)\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "KWC\\-([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "KWC\\-([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "Kyocera\\-([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "Kyocera\\-([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "MOTO\\-([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "MOTO\\-([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "UID ([0-9]+)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "UID ([0-9]+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "HUAWEI ([A-Za-z0-9\\-]+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "HUAWEI ([A-Za-z0-9\\-]+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "@([0-9a-zA-Z\\-\\.]+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "@([0-9a-zA-Z\\-\\.]+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "version: ([0-9.]+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "version: ([0-9.]+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "Motorola\\-([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "Motorola\\-([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "application/([a-zA-Z0-9\\-\\+]+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "application/([a-zA-Z0-9\\-\\+]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Signal anchor probability: ([0-9\\.]+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Signal anchor probability: ([0-9\\.]+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Signal peptide probability: ([0-9\\.]+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "Signal peptide probability: ([0-9\\.]+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "wp-image-([0-9]+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "wp-image-([0-9]+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, ";CHARSET=([a-z0-9-]+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, ";CHARSET=([a-z0-9-]+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "Huawei([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "Huawei([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "edge\\/([0-9.]+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "edge\\/([0-9.]+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "Treo([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "Treo([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "Philips([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Philips([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "HUAWEI-([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "HUAWEI-([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "Lumia ([A-Za-z0-9\\-]+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "Lumia ([A-Za-z0-9\\-]+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "DoCoMo/2\\.0 ([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "DoCoMo/2\\.0 ([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6942usize,
        id: "fe4075ae0513ba97",
        pattern: "\\@\\@([A-Z][A-Z0-9_]*)\\@\\@",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/preprocessor",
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
        index: 455usize,
        id: "6d61624ec3edadb8",
        pattern: "&amp;([A-Za-z][A-Za-z0-9]*;)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/Xss.php",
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
        index: 5001usize,
        id: "97c2f27c1af3129a",
        pattern: "Mozilla/([0-9]\\.[0-9]{1,2})",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 452usize,
        id: "4016c1cc5529e058",
        pattern: "&amp;#([0-9]+;)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/Xss.php",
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
        index: 456usize,
        id: "aa19ba2fa840ab2a",
        pattern: "&amp;([A-Za-z]{2,8}[0-9]{0,2});",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 451usize,
        id: "9b532042cb825bf4",
        pattern: "&amp;#(0*[1-9][0-9]{0,6});",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 5027usize,
        id: "c5b068ff8781780c",
        pattern: "Nokia(N[0-9]+)([A-Za-z_\\-][A-Za-z0-9_\\-]*)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 6262usize,
        id: "4c7c52a876e29261",
        pattern: "\\$(__[a-z0-9_\\-]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 5040usize,
        id: "f308f8aeaa8249c6",
        pattern: "Opera(/| )([0-9]\\.[0-9]{1,2})",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 13861usize,
        id: "4b4e31f2adc5d1ce",
        pattern: "user(,|:)(a,)?password@host \\-\\-> %s(,|:)(b,)?%s@%s\\n",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 4643usize,
        id: "3baf611d51ba4ac9",
        pattern: "Attribute \\(([0-9]+?)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/LogsController.php",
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
        index: 4828usize,
        id: "c0e13a0d804f1359",
        pattern: "Event \\(([0-9]+?)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/LogsController.php",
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
        index: 4920usize,
        id: "009ddeb99445142f",
        pattern: "KWC\\-([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4924usize,
        id: "09111b0c3f7fbd70",
        pattern: "Kyocera\\-([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4955usize,
        id: "10d2cdf6fd5f87c7",
        pattern: "MOTO\\-([A-Za-z0-9]+)",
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
        index: 5200usize,
        id: "120fad9ca069365f",
        pattern: "UID ([0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 4878usize,
        id: "165b23ebaabdf991",
        pattern: "HUAWEI ([A-Za-z0-9\\-]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4530usize,
        id: "17e428a87cad32fc",
        pattern: "@([0-9a-zA-Z\\-\\.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_sendmail.php",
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
        index: 13887usize,
        id: "20c548ccc6073227",
        pattern: "version: ([0-9.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 4986usize,
        id: "38ebfab3b149b1e3",
        pattern: "Motorola\\-([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 13073usize,
        id: "423f78411676bf80",
        pattern: "application/([a-zA-Z0-9\\-\\+]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/AppController.php",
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
        index: 5162usize,
        id: "66a6c51f2b03ce19",
        pattern: "Signal anchor probability: ([0-9\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Signalp.pm",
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
        index: 5163usize,
        id: "713b276774413507",
        pattern: "Signal peptide probability: ([0-9\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Signalp.pm",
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
        index: 13917usize,
        id: "757af01eae7146b5",
        pattern: "wp-image-([0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 4192usize,
        id: "8fce824018198570",
        pattern: ";CHARSET=([a-z0-9-]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 4895usize,
        id: "95e25e6e2250fc20",
        pattern: "Huawei([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 13226usize,
        id: "992948da31b9a1ff",
        pattern: "edge\\/([0-9.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_browser.php",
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
        index: 5199usize,
        id: "a406d7c347a75e2f",
        pattern: "Treo([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5077usize,
        id: "a71effbbad6cfcd6",
        pattern: "Philips([A-Za-z0-9]+)",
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
        index: 4879usize,
        id: "b9c20cf15696715f",
        pattern: "HUAWEI-([A-Za-z0-9]+)",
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
        index: 4947usize,
        id: "bebc55afa72e1a54",
        pattern: "Lumia ([A-Za-z0-9\\-]+)",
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
        index: 4808usize,
        id: "c1cc5b5f33a6c3f5",
        pattern: "DoCoMo/2\\.0 ([A-Za-z0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
    fn setup_rust_fe4075ae0513ba97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE4075AE0513BA97,
        GROUP_NAME,
        "count_rust_a_z_a_z0_fe4075ae0513ba97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe4075ae0513ba97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe4075ae0513ba97)]
    fn rust_fe4075ae0513ba97(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe4075ae0513ba97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe4075ae0513ba97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE4075AE0513BA97,
        GROUP_NAME,
        "count_rust_a_z_a_z0_fe4075ae0513ba97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe4075ae0513ba97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe4075ae0513ba97)]
    fn reference_fe4075ae0513ba97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe4075ae0513ba97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d61624ec3edadb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D61624EC3EDADB8,
        GROUP_NAME,
        "count_rust_amp_a_za_z_6d61624ec3edadb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d61624ec3edadb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d61624ec3edadb8)]
    fn rust_6d61624ec3edadb8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d61624ec3edadb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d61624ec3edadb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D61624EC3EDADB8,
        GROUP_NAME,
        "count_rust_amp_a_za_z_6d61624ec3edadb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d61624ec3edadb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d61624ec3edadb8)]
    fn reference_6d61624ec3edadb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d61624ec3edadb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97c2f27c1af3129a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97C2F27C1AF3129A,
        GROUP_NAME,
        "count_pcre_mozilla_0_9_0_97c2f27c1af3129a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::space_run(args = (8usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::alternating(args = (10usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97c2f27c1af3129a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97c2f27c1af3129a)]
    fn native_97c2f27c1af3129a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97c2f27c1af3129a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97c2f27c1af3129a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97C2F27C1AF3129A,
        GROUP_NAME,
        "count_rust_mozilla_0_9_0_97c2f27c1af3129a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97c2f27c1af3129a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97c2f27c1af3129a)]
    fn rust_97c2f27c1af3129a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97c2f27c1af3129a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97c2f27c1af3129a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97C2F27C1AF3129A,
        GROUP_NAME,
        "count_rust_mozilla_0_9_0_97c2f27c1af3129a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97c2f27c1af3129a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97c2f27c1af3129a)]
    fn reference_97c2f27c1af3129a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97c2f27c1af3129a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4016c1cc5529e058(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4016C1CC5529E058,
        GROUP_NAME,
        "count_rust_amp_0_9_4016c1cc5529e058"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4016c1cc5529e058)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4016c1cc5529e058)]
    fn rust_4016c1cc5529e058(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4016c1cc5529e058"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4016c1cc5529e058(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4016C1CC5529E058,
        GROUP_NAME,
        "count_rust_amp_0_9_4016c1cc5529e058"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4016c1cc5529e058)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4016c1cc5529e058)]
    fn reference_4016c1cc5529e058(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4016c1cc5529e058"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa19ba2fa840ab2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA19BA2FA840AB2A,
        GROUP_NAME,
        "count_rust_amp_a_za_z_aa19ba2fa840ab2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa19ba2fa840ab2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa19ba2fa840ab2a)]
    fn rust_aa19ba2fa840ab2a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa19ba2fa840ab2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa19ba2fa840ab2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA19BA2FA840AB2A,
        GROUP_NAME,
        "count_rust_amp_a_za_z_aa19ba2fa840ab2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa19ba2fa840ab2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa19ba2fa840ab2a)]
    fn reference_aa19ba2fa840ab2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa19ba2fa840ab2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b532042cb825bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B532042CB825BF4,
        GROUP_NAME,
        "count_rust_amp_0_1_9_9b532042cb825bf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b532042cb825bf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b532042cb825bf4)]
    fn rust_9b532042cb825bf4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b532042cb825bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b532042cb825bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B532042CB825BF4,
        GROUP_NAME,
        "count_rust_amp_0_1_9_9b532042cb825bf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b532042cb825bf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b532042cb825bf4)]
    fn reference_9b532042cb825bf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b532042cb825bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5b068ff8781780c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5B068FF8781780C,
        GROUP_NAME,
        "count_rust_nokia_n_0_9_c5b068ff8781780c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5b068ff8781780c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5b068ff8781780c)]
    fn rust_c5b068ff8781780c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5b068ff8781780c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5b068ff8781780c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5B068FF8781780C,
        GROUP_NAME,
        "count_rust_nokia_n_0_9_c5b068ff8781780c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5b068ff8781780c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5b068ff8781780c)]
    fn reference_c5b068ff8781780c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5b068ff8781780c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c7c52a876e29261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C7C52A876E29261,
        GROUP_NAME,
        "count_rust_a_z0_9_4c7c52a876e29261"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c7c52a876e29261)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c7c52a876e29261)]
    fn rust_4c7c52a876e29261(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c7c52a876e29261"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c7c52a876e29261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C7C52A876E29261,
        GROUP_NAME,
        "count_rust_a_z0_9_4c7c52a876e29261"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c7c52a876e29261)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c7c52a876e29261)]
    fn reference_4c7c52a876e29261(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c7c52a876e29261"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f308f8aeaa8249c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F308F8AEAA8249C6,
        GROUP_NAME,
        "count_pcre_opera_0_9_0_f308f8aeaa8249c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f308f8aeaa8249c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f308f8aeaa8249c6)]
    fn native_f308f8aeaa8249c6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f308f8aeaa8249c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f308f8aeaa8249c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F308F8AEAA8249C6,
        GROUP_NAME,
        "count_rust_opera_0_9_0_f308f8aeaa8249c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f308f8aeaa8249c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f308f8aeaa8249c6)]
    fn rust_f308f8aeaa8249c6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f308f8aeaa8249c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f308f8aeaa8249c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F308F8AEAA8249C6,
        GROUP_NAME,
        "count_rust_opera_0_9_0_f308f8aeaa8249c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f308f8aeaa8249c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f308f8aeaa8249c6)]
    fn reference_f308f8aeaa8249c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f308f8aeaa8249c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b4e31f2adc5d1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B4E31F2ADC5D1CE,
        GROUP_NAME,
        "count_rust_user_a_password_host_4b4e31f2adc5d1ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b4e31f2adc5d1ce)]
    fn rust_4b4e31f2adc5d1ce(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b4e31f2adc5d1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b4e31f2adc5d1ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B4E31F2ADC5D1CE,
        GROUP_NAME,
        "count_rust_user_a_password_host_4b4e31f2adc5d1ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b4e31f2adc5d1ce)]
    fn reference_4b4e31f2adc5d1ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b4e31f2adc5d1ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3baf611d51ba4ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BAF611D51BA4AC9,
        GROUP_NAME,
        "count_rust_attribute_0_9_3baf611d51ba4ac9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3baf611d51ba4ac9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3baf611d51ba4ac9)]
    fn rust_3baf611d51ba4ac9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3baf611d51ba4ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3baf611d51ba4ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BAF611D51BA4AC9,
        GROUP_NAME,
        "count_rust_attribute_0_9_3baf611d51ba4ac9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3baf611d51ba4ac9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3baf611d51ba4ac9)]
    fn reference_3baf611d51ba4ac9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3baf611d51ba4ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0e13a0d804f1359(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0E13A0D804F1359,
        GROUP_NAME,
        "count_rust_event_0_9_c0e13a0d804f1359"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0e13a0d804f1359)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0e13a0d804f1359)]
    fn rust_c0e13a0d804f1359(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0e13a0d804f1359"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0e13a0d804f1359(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0E13A0D804F1359,
        GROUP_NAME,
        "count_rust_event_0_9_c0e13a0d804f1359"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0e13a0d804f1359)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0e13a0d804f1359)]
    fn reference_c0e13a0d804f1359(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0e13a0d804f1359"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_009ddeb99445142f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_009DDEB99445142F,
        GROUP_NAME,
        "count_rust_kwc_a_za_z0_009ddeb99445142f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_009ddeb99445142f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_009ddeb99445142f)]
    fn rust_009ddeb99445142f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_009ddeb99445142f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_009ddeb99445142f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_009DDEB99445142F,
        GROUP_NAME,
        "count_rust_kwc_a_za_z0_009ddeb99445142f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_009ddeb99445142f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_009ddeb99445142f)]
    fn reference_009ddeb99445142f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_009ddeb99445142f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09111b0c3f7fbd70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09111B0C3F7FBD70,
        GROUP_NAME,
        "count_rust_kyocera_a_za_z0_09111b0c3f7fbd70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09111b0c3f7fbd70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09111b0c3f7fbd70)]
    fn rust_09111b0c3f7fbd70(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09111b0c3f7fbd70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09111b0c3f7fbd70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09111B0C3F7FBD70,
        GROUP_NAME,
        "count_rust_kyocera_a_za_z0_09111b0c3f7fbd70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09111b0c3f7fbd70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09111b0c3f7fbd70)]
    fn reference_09111b0c3f7fbd70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09111b0c3f7fbd70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10d2cdf6fd5f87c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10D2CDF6FD5F87C7,
        GROUP_NAME,
        "count_rust_moto_a_za_z0_10d2cdf6fd5f87c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10d2cdf6fd5f87c7)]
    fn rust_10d2cdf6fd5f87c7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10d2cdf6fd5f87c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10d2cdf6fd5f87c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10D2CDF6FD5F87C7,
        GROUP_NAME,
        "count_rust_moto_a_za_z0_10d2cdf6fd5f87c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10d2cdf6fd5f87c7)]
    fn reference_10d2cdf6fd5f87c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10d2cdf6fd5f87c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_120fad9ca069365f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_120FAD9CA069365F,
        GROUP_NAME,
        "count_rust_uid_0_9_120fad9ca069365f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_120fad9ca069365f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_120fad9ca069365f)]
    fn rust_120fad9ca069365f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_120fad9ca069365f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_120fad9ca069365f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_120FAD9CA069365F,
        GROUP_NAME,
        "count_rust_uid_0_9_120fad9ca069365f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_120fad9ca069365f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_120fad9ca069365f)]
    fn reference_120fad9ca069365f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_120fad9ca069365f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_165b23ebaabdf991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_165B23EBAABDF991,
        GROUP_NAME,
        "count_rust_huawei_a_za_z0_165b23ebaabdf991"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::space_run(args = (8usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::alternating(args = (10usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_165b23ebaabdf991)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_165b23ebaabdf991)]
    fn rust_165b23ebaabdf991(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_165b23ebaabdf991"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_165b23ebaabdf991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_165B23EBAABDF991,
        GROUP_NAME,
        "count_rust_huawei_a_za_z0_165b23ebaabdf991"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_165b23ebaabdf991)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_165b23ebaabdf991)]
    fn reference_165b23ebaabdf991(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_165b23ebaabdf991"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17e428a87cad32fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17E428A87CAD32FC,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_17e428a87cad32fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17e428a87cad32fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17e428a87cad32fc)]
    fn native_17e428a87cad32fc(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17e428a87cad32fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17e428a87cad32fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17E428A87CAD32FC,
        GROUP_NAME,
        "count_rust_0_9a_za_z_17e428a87cad32fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17e428a87cad32fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17e428a87cad32fc)]
    fn rust_17e428a87cad32fc(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17e428a87cad32fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17e428a87cad32fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17E428A87CAD32FC,
        GROUP_NAME,
        "count_rust_0_9a_za_z_17e428a87cad32fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17e428a87cad32fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17e428a87cad32fc)]
    fn reference_17e428a87cad32fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17e428a87cad32fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20c548ccc6073227(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20C548CCC6073227,
        GROUP_NAME,
        "count_rust_version_0_9_20c548ccc6073227"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20c548ccc6073227)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20c548ccc6073227)]
    fn rust_20c548ccc6073227(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20c548ccc6073227"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20c548ccc6073227(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20C548CCC6073227,
        GROUP_NAME,
        "count_rust_version_0_9_20c548ccc6073227"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20c548ccc6073227)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20c548ccc6073227)]
    fn reference_20c548ccc6073227(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20c548ccc6073227"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38ebfab3b149b1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38EBFAB3B149B1E3,
        GROUP_NAME,
        "count_rust_motorola_a_za_z0_38ebfab3b149b1e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38ebfab3b149b1e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38ebfab3b149b1e3)]
    fn rust_38ebfab3b149b1e3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38ebfab3b149b1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38ebfab3b149b1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38EBFAB3B149B1E3,
        GROUP_NAME,
        "count_rust_motorola_a_za_z0_38ebfab3b149b1e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38ebfab3b149b1e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38ebfab3b149b1e3)]
    fn reference_38ebfab3b149b1e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38ebfab3b149b1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_423f78411676bf80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_423F78411676BF80,
        GROUP_NAME,
        "count_rust_application_a_za_z0_423f78411676bf80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_423f78411676bf80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_423f78411676bf80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_423f78411676bf80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_423f78411676bf80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_423f78411676bf80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_423f78411676bf80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_423f78411676bf80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_423f78411676bf80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_423f78411676bf80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_423f78411676bf80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_423f78411676bf80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_423f78411676bf80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_423f78411676bf80)]
    fn rust_423f78411676bf80(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_423f78411676bf80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_423f78411676bf80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_423F78411676BF80,
        GROUP_NAME,
        "count_rust_application_a_za_z0_423f78411676bf80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_423f78411676bf80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_423f78411676bf80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_423f78411676bf80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_423f78411676bf80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_423f78411676bf80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_423f78411676bf80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_423f78411676bf80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_423f78411676bf80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_423f78411676bf80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_423f78411676bf80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_423f78411676bf80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_423f78411676bf80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_423f78411676bf80)]
    fn reference_423f78411676bf80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_423f78411676bf80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66a6c51f2b03ce19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66A6C51F2B03CE19,
        GROUP_NAME,
        "count_rust_signal_anchor_probability_0_66a6c51f2b03ce19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66a6c51f2b03ce19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66a6c51f2b03ce19)]
    fn rust_66a6c51f2b03ce19(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66a6c51f2b03ce19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66a6c51f2b03ce19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66A6C51F2B03CE19,
        GROUP_NAME,
        "count_rust_signal_anchor_probability_0_66a6c51f2b03ce19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66a6c51f2b03ce19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66a6c51f2b03ce19)]
    fn reference_66a6c51f2b03ce19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66a6c51f2b03ce19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_713b276774413507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_713B276774413507,
        GROUP_NAME,
        "count_rust_signal_peptide_probability_0_713b276774413507"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_713b276774413507)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_713b276774413507)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_713b276774413507)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_713b276774413507)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_713b276774413507)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_713b276774413507)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_713b276774413507)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_713b276774413507)]
    #[bench::space_run(args = (8usize), setup = setup_rust_713b276774413507)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_713b276774413507)]
    #[bench::alternating(args = (10usize), setup = setup_rust_713b276774413507)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_713b276774413507)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_713b276774413507)]
    fn rust_713b276774413507(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_713b276774413507"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_713b276774413507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_713B276774413507,
        GROUP_NAME,
        "count_rust_signal_peptide_probability_0_713b276774413507"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_713b276774413507)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_713b276774413507)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_713b276774413507)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_713b276774413507)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_713b276774413507)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_713b276774413507)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_713b276774413507)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_713b276774413507)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_713b276774413507)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_713b276774413507)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_713b276774413507)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_713b276774413507)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_713b276774413507)]
    fn reference_713b276774413507(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_713b276774413507"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_757af01eae7146b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_757AF01EAE7146B5,
        GROUP_NAME,
        "count_rust_wp_image_0_9_757af01eae7146b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_757af01eae7146b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_757af01eae7146b5)]
    fn rust_757af01eae7146b5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_757af01eae7146b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_757af01eae7146b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_757AF01EAE7146B5,
        GROUP_NAME,
        "count_rust_wp_image_0_9_757af01eae7146b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_757af01eae7146b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_757af01eae7146b5)]
    fn reference_757af01eae7146b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_757af01eae7146b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fce824018198570(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FCE824018198570,
        GROUP_NAME,
        "count_rust_charset_a_z0_9_8fce824018198570"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fce824018198570)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fce824018198570)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fce824018198570)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fce824018198570)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fce824018198570)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fce824018198570)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fce824018198570)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fce824018198570)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fce824018198570)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fce824018198570)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fce824018198570)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fce824018198570)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fce824018198570)]
    fn rust_8fce824018198570(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fce824018198570"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fce824018198570(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FCE824018198570,
        GROUP_NAME,
        "count_rust_charset_a_z0_9_8fce824018198570"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fce824018198570)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fce824018198570)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fce824018198570)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fce824018198570)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fce824018198570)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fce824018198570)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fce824018198570)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fce824018198570)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fce824018198570)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fce824018198570)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fce824018198570)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fce824018198570)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fce824018198570)]
    fn reference_8fce824018198570(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fce824018198570"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95e25e6e2250fc20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95E25E6E2250FC20,
        GROUP_NAME,
        "count_rust_huawei_a_za_z0_95e25e6e2250fc20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95e25e6e2250fc20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95e25e6e2250fc20)]
    fn rust_95e25e6e2250fc20(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95e25e6e2250fc20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95e25e6e2250fc20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95E25E6E2250FC20,
        GROUP_NAME,
        "count_rust_huawei_a_za_z0_95e25e6e2250fc20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95e25e6e2250fc20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95e25e6e2250fc20)]
    fn reference_95e25e6e2250fc20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95e25e6e2250fc20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_992948da31b9a1ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_992948DA31B9A1FF,
        GROUP_NAME,
        "count_rust_edge_0_9_992948da31b9a1ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_992948da31b9a1ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_992948da31b9a1ff)]
    fn rust_992948da31b9a1ff(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_992948da31b9a1ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_992948da31b9a1ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_992948DA31B9A1FF,
        GROUP_NAME,
        "count_rust_edge_0_9_992948da31b9a1ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_992948da31b9a1ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_992948da31b9a1ff)]
    fn reference_992948da31b9a1ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_992948da31b9a1ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a406d7c347a75e2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A406D7C347A75E2F,
        GROUP_NAME,
        "count_rust_treo_a_za_z0_a406d7c347a75e2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a406d7c347a75e2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a406d7c347a75e2f)]
    fn rust_a406d7c347a75e2f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a406d7c347a75e2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a406d7c347a75e2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A406D7C347A75E2F,
        GROUP_NAME,
        "count_rust_treo_a_za_z0_a406d7c347a75e2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a406d7c347a75e2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a406d7c347a75e2f)]
    fn reference_a406d7c347a75e2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a406d7c347a75e2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a71effbbad6cfcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A71EFFBBAD6CFCD6,
        GROUP_NAME,
        "count_rust_philips_a_za_z0_a71effbbad6cfcd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a71effbbad6cfcd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a71effbbad6cfcd6)]
    fn rust_a71effbbad6cfcd6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a71effbbad6cfcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a71effbbad6cfcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A71EFFBBAD6CFCD6,
        GROUP_NAME,
        "count_rust_philips_a_za_z0_a71effbbad6cfcd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a71effbbad6cfcd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a71effbbad6cfcd6)]
    fn reference_a71effbbad6cfcd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a71effbbad6cfcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9c20cf15696715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9C20CF15696715F,
        GROUP_NAME,
        "count_rust_huawei_a_za_z0_b9c20cf15696715f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9c20cf15696715f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9c20cf15696715f)]
    fn rust_b9c20cf15696715f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9c20cf15696715f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9c20cf15696715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9C20CF15696715F,
        GROUP_NAME,
        "count_rust_huawei_a_za_z0_b9c20cf15696715f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9c20cf15696715f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9c20cf15696715f)]
    fn reference_b9c20cf15696715f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9c20cf15696715f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bebc55afa72e1a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEBC55AFA72E1A54,
        GROUP_NAME,
        "count_rust_lumia_a_za_z0_bebc55afa72e1a54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bebc55afa72e1a54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bebc55afa72e1a54)]
    fn rust_bebc55afa72e1a54(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bebc55afa72e1a54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bebc55afa72e1a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEBC55AFA72E1A54,
        GROUP_NAME,
        "count_rust_lumia_a_za_z0_bebc55afa72e1a54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bebc55afa72e1a54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bebc55afa72e1a54)]
    fn reference_bebc55afa72e1a54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bebc55afa72e1a54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1cc5b5f33a6c3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1CC5B5F33A6C3F5,
        GROUP_NAME,
        "count_rust_docomo_2_0_a_c1cc5b5f33a6c3f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1cc5b5f33a6c3f5)]
    fn rust_c1cc5b5f33a6c3f5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1cc5b5f33a6c3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1cc5b5f33a6c3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1CC5B5F33A6C3F5,
        GROUP_NAME,
        "count_rust_docomo_2_0_a_c1cc5b5f33a6c3f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1cc5b5f33a6c3f5)]
    fn reference_c1cc5b5f33a6c3f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1cc5b5f33a6c3f5"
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
                criterion::BenchmarkId::new(RUST_FE4075AE0513BA97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe4075ae0513ba97(regime);
                    bencher.iter(|| rust_fe4075ae0513ba97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE4075AE0513BA97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe4075ae0513ba97(regime);
                    bencher.iter(|| reference_fe4075ae0513ba97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D61624EC3EDADB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d61624ec3edadb8(regime);
                    bencher.iter(|| rust_6d61624ec3edadb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D61624EC3EDADB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d61624ec3edadb8(regime);
                    bencher.iter(|| reference_6d61624ec3edadb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97C2F27C1AF3129A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97c2f27c1af3129a(regime);
                    bencher.iter(|| native_97c2f27c1af3129a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97C2F27C1AF3129A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97c2f27c1af3129a(regime);
                    bencher.iter(|| rust_97c2f27c1af3129a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97C2F27C1AF3129A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97c2f27c1af3129a(regime);
                    bencher.iter(|| reference_97c2f27c1af3129a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4016C1CC5529E058.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4016c1cc5529e058(regime);
                    bencher.iter(|| rust_4016c1cc5529e058(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4016C1CC5529E058.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4016c1cc5529e058(regime);
                    bencher.iter(|| reference_4016c1cc5529e058(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA19BA2FA840AB2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa19ba2fa840ab2a(regime);
                    bencher.iter(|| rust_aa19ba2fa840ab2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA19BA2FA840AB2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa19ba2fa840ab2a(regime);
                    bencher.iter(|| reference_aa19ba2fa840ab2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B532042CB825BF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b532042cb825bf4(regime);
                    bencher.iter(|| rust_9b532042cb825bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B532042CB825BF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b532042cb825bf4(regime);
                    bencher.iter(|| reference_9b532042cb825bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5B068FF8781780C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5b068ff8781780c(regime);
                    bencher.iter(|| rust_c5b068ff8781780c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5B068FF8781780C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5b068ff8781780c(regime);
                    bencher.iter(|| reference_c5b068ff8781780c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C7C52A876E29261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c7c52a876e29261(regime);
                    bencher.iter(|| rust_4c7c52a876e29261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C7C52A876E29261.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c7c52a876e29261(regime);
                    bencher.iter(|| reference_4c7c52a876e29261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F308F8AEAA8249C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f308f8aeaa8249c6(regime);
                    bencher.iter(|| native_f308f8aeaa8249c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F308F8AEAA8249C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f308f8aeaa8249c6(regime);
                    bencher.iter(|| rust_f308f8aeaa8249c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F308F8AEAA8249C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f308f8aeaa8249c6(regime);
                    bencher.iter(|| reference_f308f8aeaa8249c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B4E31F2ADC5D1CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b4e31f2adc5d1ce(regime);
                    bencher.iter(|| rust_4b4e31f2adc5d1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B4E31F2ADC5D1CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b4e31f2adc5d1ce(regime);
                    bencher.iter(|| reference_4b4e31f2adc5d1ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BAF611D51BA4AC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3baf611d51ba4ac9(regime);
                    bencher.iter(|| rust_3baf611d51ba4ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BAF611D51BA4AC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3baf611d51ba4ac9(regime);
                    bencher.iter(|| reference_3baf611d51ba4ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0E13A0D804F1359.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0e13a0d804f1359(regime);
                    bencher.iter(|| rust_c0e13a0d804f1359(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0E13A0D804F1359.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0e13a0d804f1359(regime);
                    bencher.iter(|| reference_c0e13a0d804f1359(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_009DDEB99445142F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_009ddeb99445142f(regime);
                    bencher.iter(|| rust_009ddeb99445142f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_009DDEB99445142F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_009ddeb99445142f(regime);
                    bencher.iter(|| reference_009ddeb99445142f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09111B0C3F7FBD70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09111b0c3f7fbd70(regime);
                    bencher.iter(|| rust_09111b0c3f7fbd70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09111B0C3F7FBD70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09111b0c3f7fbd70(regime);
                    bencher.iter(|| reference_09111b0c3f7fbd70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10D2CDF6FD5F87C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10d2cdf6fd5f87c7(regime);
                    bencher.iter(|| rust_10d2cdf6fd5f87c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10D2CDF6FD5F87C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10d2cdf6fd5f87c7(regime);
                    bencher.iter(|| reference_10d2cdf6fd5f87c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_120FAD9CA069365F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_120fad9ca069365f(regime);
                    bencher.iter(|| rust_120fad9ca069365f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_120FAD9CA069365F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_120fad9ca069365f(regime);
                    bencher.iter(|| reference_120fad9ca069365f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_165B23EBAABDF991.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_165b23ebaabdf991(regime);
                    bencher.iter(|| rust_165b23ebaabdf991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_165B23EBAABDF991.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_165b23ebaabdf991(regime);
                    bencher.iter(|| reference_165b23ebaabdf991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17E428A87CAD32FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17e428a87cad32fc(regime);
                    bencher.iter(|| native_17e428a87cad32fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17E428A87CAD32FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17e428a87cad32fc(regime);
                    bencher.iter(|| rust_17e428a87cad32fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17E428A87CAD32FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17e428a87cad32fc(regime);
                    bencher.iter(|| reference_17e428a87cad32fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20C548CCC6073227.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20c548ccc6073227(regime);
                    bencher.iter(|| rust_20c548ccc6073227(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20C548CCC6073227.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20c548ccc6073227(regime);
                    bencher.iter(|| reference_20c548ccc6073227(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38EBFAB3B149B1E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38ebfab3b149b1e3(regime);
                    bencher.iter(|| rust_38ebfab3b149b1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38EBFAB3B149B1E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38ebfab3b149b1e3(regime);
                    bencher.iter(|| reference_38ebfab3b149b1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_423F78411676BF80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_423f78411676bf80(regime);
                    bencher.iter(|| rust_423f78411676bf80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_423F78411676BF80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_423f78411676bf80(regime);
                    bencher.iter(|| reference_423f78411676bf80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66A6C51F2B03CE19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66a6c51f2b03ce19(regime);
                    bencher.iter(|| rust_66a6c51f2b03ce19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66A6C51F2B03CE19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66a6c51f2b03ce19(regime);
                    bencher.iter(|| reference_66a6c51f2b03ce19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_713B276774413507.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_713b276774413507(regime);
                    bencher.iter(|| rust_713b276774413507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_713B276774413507.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_713b276774413507(regime);
                    bencher.iter(|| reference_713b276774413507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_757AF01EAE7146B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_757af01eae7146b5(regime);
                    bencher.iter(|| rust_757af01eae7146b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_757AF01EAE7146B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_757af01eae7146b5(regime);
                    bencher.iter(|| reference_757af01eae7146b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FCE824018198570.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fce824018198570(regime);
                    bencher.iter(|| rust_8fce824018198570(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FCE824018198570.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fce824018198570(regime);
                    bencher.iter(|| reference_8fce824018198570(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95E25E6E2250FC20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95e25e6e2250fc20(regime);
                    bencher.iter(|| rust_95e25e6e2250fc20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95E25E6E2250FC20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95e25e6e2250fc20(regime);
                    bencher.iter(|| reference_95e25e6e2250fc20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_992948DA31B9A1FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_992948da31b9a1ff(regime);
                    bencher.iter(|| rust_992948da31b9a1ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_992948DA31B9A1FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_992948da31b9a1ff(regime);
                    bencher.iter(|| reference_992948da31b9a1ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A406D7C347A75E2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a406d7c347a75e2f(regime);
                    bencher.iter(|| rust_a406d7c347a75e2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A406D7C347A75E2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a406d7c347a75e2f(regime);
                    bencher.iter(|| reference_a406d7c347a75e2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A71EFFBBAD6CFCD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a71effbbad6cfcd6(regime);
                    bencher.iter(|| rust_a71effbbad6cfcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A71EFFBBAD6CFCD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a71effbbad6cfcd6(regime);
                    bencher.iter(|| reference_a71effbbad6cfcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9C20CF15696715F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9c20cf15696715f(regime);
                    bencher.iter(|| rust_b9c20cf15696715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9C20CF15696715F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9c20cf15696715f(regime);
                    bencher.iter(|| reference_b9c20cf15696715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEBC55AFA72E1A54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bebc55afa72e1a54(regime);
                    bencher.iter(|| rust_bebc55afa72e1a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEBC55AFA72E1A54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bebc55afa72e1a54(regime);
                    bencher.iter(|| reference_bebc55afa72e1a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1CC5B5F33A6C3F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1cc5b5f33a6c3f5(regime);
                    bencher.iter(|| rust_c1cc5b5f33a6c3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1CC5B5F33A6C3F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1cc5b5f33a6c3f5(regime);
                    bencher.iter(|| reference_c1cc5b5f33a6c3f5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_FE4075AE0513BA97 , REFERENCE_FE4075AE0513BA97 , RUST_6D61624EC3EDADB8 , REFERENCE_6D61624EC3EDADB8 , NATIVE_97C2F27C1AF3129A , RUST_97C2F27C1AF3129A , REFERENCE_97C2F27C1AF3129A , RUST_4016C1CC5529E058 , REFERENCE_4016C1CC5529E058 , RUST_AA19BA2FA840AB2A , REFERENCE_AA19BA2FA840AB2A , RUST_9B532042CB825BF4 , REFERENCE_9B532042CB825BF4 , RUST_C5B068FF8781780C , REFERENCE_C5B068FF8781780C , RUST_4C7C52A876E29261 , REFERENCE_4C7C52A876E29261 , NATIVE_F308F8AEAA8249C6 , RUST_F308F8AEAA8249C6 , REFERENCE_F308F8AEAA8249C6 , RUST_4B4E31F2ADC5D1CE , REFERENCE_4B4E31F2ADC5D1CE , RUST_3BAF611D51BA4AC9 , REFERENCE_3BAF611D51BA4AC9 , RUST_C0E13A0D804F1359 , REFERENCE_C0E13A0D804F1359 , RUST_009DDEB99445142F , REFERENCE_009DDEB99445142F , RUST_09111B0C3F7FBD70 , REFERENCE_09111B0C3F7FBD70 , RUST_10D2CDF6FD5F87C7 , REFERENCE_10D2CDF6FD5F87C7 , RUST_120FAD9CA069365F , REFERENCE_120FAD9CA069365F , RUST_165B23EBAABDF991 , REFERENCE_165B23EBAABDF991 , NATIVE_17E428A87CAD32FC , RUST_17E428A87CAD32FC , REFERENCE_17E428A87CAD32FC , RUST_20C548CCC6073227 , REFERENCE_20C548CCC6073227 , RUST_38EBFAB3B149B1E3 , REFERENCE_38EBFAB3B149B1E3 , RUST_423F78411676BF80 , REFERENCE_423F78411676BF80 , RUST_66A6C51F2B03CE19 , REFERENCE_66A6C51F2B03CE19 , RUST_713B276774413507 , REFERENCE_713B276774413507 , RUST_757AF01EAE7146B5 , REFERENCE_757AF01EAE7146B5 , RUST_8FCE824018198570 , REFERENCE_8FCE824018198570 , RUST_95E25E6E2250FC20 , REFERENCE_95E25E6E2250FC20 , RUST_992948DA31B9A1FF , REFERENCE_992948DA31B9A1FF , RUST_A406D7C347A75E2F , REFERENCE_A406D7C347A75E2F , RUST_A71EFFBBAD6CFCD6 , REFERENCE_A71EFFBBAD6CFCD6 , RUST_B9C20CF15696715F , REFERENCE_B9C20CF15696715F , RUST_BEBC55AFA72E1A54 , REFERENCE_BEBC55AFA72E1A54 , RUST_C1CC5B5F33A6C3F5 , REFERENCE_C1CC5B5F33A6C3F5] , } , } ,);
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
