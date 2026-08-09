//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_unicode_002";
regexity::regex!(Native0, "[^a-zA-Z0-9+=/]", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^a-zA-Z0-9+=/]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "[\\x79\\x28-\\x2a\\x77\\xf9\\x21\\x2a\\x35\\x36\\x33\\x3a\\x3b\\x01-\\x0f\\x1a\\x1c]",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "[\\x79\\x28-\\x2a\\x77\\xf9\\x21\\x2a\\x35\\x36\\x33\\x3a\\x3b\\x01-\\x0f\\x1a\\x1c]",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[\\p{L}\\p{N}]", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[\\p{L}\\p{N}]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^a-zA-Z0-9-_:]", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^a-zA-Z0-9-_:]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\p{Z}|\\p{S}|\\p{P}", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\p{Z}|\\p{S}|\\p{P}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[^a-z0-9_,-]", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[^a-z0-9_,-]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[^-*.+a-zA-Z0-9]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[^-*.+a-zA-Z0-9]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "[^a-z0-9-~+_.?#=!&;,/:%@$\\|*'()\\[\\]\\x80-\\xff]",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "[^a-z0-9-~+_.?#=!&;,/:%@$\\|*'()\\[\\]\\x80-\\xff]",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^a-zA-Z_0-9\\-]", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^a-zA-Z_0-9\\-]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[^-*.a-zA-Z0-9]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[^-*.a-zA-Z0-9]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[^\\x{80}-\\x{F7} a-z0-9@+_.'-]", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[^\\x{80}-\\x{F7} a-z0-9@+_.'-]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^CDEIJKUVGFB]", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^CDEIJKUVGFB]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^A-Za-z0-9\\-\\._~]", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^A-Za-z0-9\\-\\._~]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[^a-zA-Z0-9!#$%&'*+\\/=?^_`{|}~\\.-]",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "[^a-zA-Z0-9!#$%&'*+\\/=?^_`{|}~\\.-]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^\\x20-\\x7f]", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^\\x20-\\x7f]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[^\\x20-\\x7e]", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[^\\x20-\\x7e]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[^A-Za-z0-9_\\/\\\\]", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[^A-Za-z0-9_\\/\\\\]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[^[:print:]]", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[^[:print:]]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "[\\u061C\\u200E\\u200F\\u202a-\\u202e\\u2066-\\u2069]",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "[\\u061C\\u200E\\u200F\\u202a-\\u202e\\u2066-\\u2069]",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[^-_.a-zA-Z0-9]", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^-_.a-zA-Z0-9]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^-[[:word:]]]", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^-[[:word:]]]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "[-–—―.。・（）()［］｛｝{}【】⟨⟩、､,，،…‥〽「」『』〜~！!：:？?\"'|_＿“”‘’;/⁄／«»]",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "[-–—―.。・（）()［］｛｝{}【】⟨⟩、､,，،…‥〽「」『』〜~！!：:？?\"'|_＿“”‘’;/⁄／«»]",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^A-Za-z0-9_-]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^A-Za-z0-9_-]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^A-Za-z;q=0-9\\.\\-,]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^A-Za-z;q=0-9\\.\\-,]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^\\x20-\\x7E\\t]", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^\\x20-\\x7E\\t]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "[^\\x00-\\x23\\x25-\\x2F\\x3A-\\x40\\x5B-\\x5E\\x60\\x7B-\\x7F]",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "[^\\x00-\\x23\\x25-\\x2F\\x3A-\\x40\\x5B-\\x5E\\x60\\x7B-\\x7F]",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[^A-Za-z0-9!#$%&'*+\\/=?^_`{|}~ -]",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[^A-Za-z0-9!#$%&'*+\\/=?^_`{|}~ -]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^a-z0-9+\\-\\=? ]", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^a-z0-9+\\-\\=? ]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^-a-zA-Z0-9_.]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^-a-zA-Z0-9_.]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[\\x{10000}-\\x{10FFFF}]", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[\\x{10000}-\\x{10FFFF}]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^A-Za-z0-9 ]", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^A-Za-z0-9 ]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^a-zA-Z0-9-_\\.]", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^a-zA-Z0-9-_\\.]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6077usize,
        id: "1798207c987ac31a",
        pattern: "[^a-zA-Z0-9+=/]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 5839usize,
        id: "1942948603e07cca",
        pattern: "[\\x79\\x28-\\x2a\\x77\\xf9\\x21\\x2a\\x35\\x36\\x33\\x3a\\x3b\\x01-\\x0f\\x1a\\x1c]",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-1111/cve-2018-1111.rules",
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
        index: 5701usize,
        id: "19cd123fa99edc0f",
        pattern: "[\\p{L}\\p{N}]",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Elasticsearch/Framework/DataAbstractionLayer/ElasticsearchTokenizer.php",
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
        index: 6083usize,
        id: "1a2baa6b810e0117",
        pattern: "[^a-zA-Z0-9-_:]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 8124usize,
        id: "1f895735fcbf3a34",
        pattern: "\\p{Z}|\\p{S}|\\p{P}",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Rules/Password.php",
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
        index: 6070usize,
        id: "28bcdd09b2c901ff",
        pattern: "[^a-z0-9_,-]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-query.php",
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
        index: 5868usize,
        id: "2dd67956be6abd81",
        pattern: "[^-*.+a-zA-Z0-9]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/post.php",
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
        index: 6053usize,
        id: "315499a86f01566c",
        pattern: "[^a-z0-9-~+_.?#=!&;,/:%@$\\|*'()\\[\\]\\x80-\\xff]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 6109usize,
        id: "3350a0fd5f86ba79",
        pattern: "[^a-zA-Z_0-9\\-]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/includes/install.core.inc",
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
        index: 5869usize,
        id: "38291b9908a95096",
        pattern: "[^-*.a-zA-Z0-9]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/post.php",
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
        index: 6044usize,
        id: "3a7dff37ad207ea7",
        pattern: "[^\\x{80}-\\x{F7} a-z0-9@+_.'-]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/user/src/Plugin/Validation/Constraint/UserNameConstraintValidator.php",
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
        index: 5956usize,
        id: "44ed143a55fe8549",
        pattern: "[^CDEIJKUVGFB]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Seq/EncodedSeq.pm",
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
        index: 5939usize,
        id: "459bc1357daaa3f9",
        pattern: "[^A-Za-z0-9\\-\\._~]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/Escape.pm",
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
        index: 6074usize,
        id: "4893ae8bfa6cd5fd",
        pattern: "[^a-zA-Z0-9!#$%&'*+\\/=?^_`{|}~\\.-]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 6041usize,
        id: "4d33c5d385e5a07b",
        pattern: "[^\\x20-\\x7f]",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 6040usize,
        id: "4d3dc5d385edf500",
        pattern: "[^\\x20-\\x7e]",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Http/EgressHostValidator.php",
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
        index: 5949usize,
        id: "5132054db343c549",
        pattern: "[^A-Za-z0-9_\\/\\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Console/ObserverMakeCommand.php",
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
        index: 5963usize,
        id: "5df850359b3ca86c",
        pattern: "[^[:print:]]",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/chef-config/lib/chef-config/path_helper.rb",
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
        index: 5779usize,
        id: "5f0dd448676335da",
        pattern: "[\\u061C\\u200E\\u200F\\u202a-\\u202e\\u2066-\\u2069]",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/article.rb",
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
        index: 5879usize,
        id: "635ec5b3decb248b",
        pattern: "[^-_.a-zA-Z0-9]",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/buffer/file_single_chunk.rb",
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
        index: 5875usize,
        id: "65a7c837aaec5dea",
        pattern: "[^-[[:word:]]]",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/helpers/tags/base.rb",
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
        index: 5449usize,
        id: "668adec2a69d5d79",
        pattern: "[-–—―.。・（）()［］｛｝{}【】⟨⟩、､,，،…‥〽「」『』〜~！!：:？?\"'|_＿“”‘’;/⁄／«»]",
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
        index: 5943usize,
        id: "67e9df8323adfbcd",
        pattern: "[^A-Za-z0-9_-]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 5952usize,
        id: "6828e496d84698f5",
        pattern: "[^A-Za-z;q=0-9\\.\\-,]",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Install/Util.pm",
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
        index: 6037usize,
        id: "6a060f739c7ec008",
        pattern: "[^\\x20-\\x7E\\t]",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/ack",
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
        index: 6029usize,
        id: "6bc6ee809c8ac19b",
        pattern: "[^\\x00-\\x23\\x25-\\x2F\\x3A-\\x40\\x5B-\\x5E\\x60\\x7B-\\x7F]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/JSON/PP.pm",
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
        index: 5934usize,
        id: "6be24625f073ca85",
        pattern: "[^A-Za-z0-9!#$%&'*+\\/=?^_`{|}~ -]",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 6052usize,
        id: "726827291138deb7",
        pattern: "[^a-z0-9+\\-\\=? ]",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Mailer/Message.php",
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
        index: 5883usize,
        id: "766440e6d83d6019",
        pattern: "[^-a-zA-Z0-9_.]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
        index: 5846usize,
        id: "782ee182df787afa",
        pattern: "[\\x{10000}-\\x{10FFFF}]",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Tracker/Request.php",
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
        index: 5933usize,
        id: "79d222c283026c7d",
        pattern: "[^A-Za-z0-9 ]",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/CoreConsole/Commands/GenerateSystemCheck.php",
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
        index: 6084usize,
        id: "7b37b0aa91bed09b",
        pattern: "[^a-zA-Z0-9-_\\.]",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Checkout/Cart/LineItem/LineItem.php",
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
    fn setup_rust_1798207c987ac31a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1798207C987AC31A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1798207c987ac31a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1798207c987ac31a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1798207c987ac31a)]
    fn rust_1798207c987ac31a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1798207c987ac31a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1798207c987ac31a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1798207C987AC31A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1798207c987ac31a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1798207c987ac31a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1798207c987ac31a)]
    fn reference_1798207c987ac31a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1798207c987ac31a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1942948603e07cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1942948603E07CCA,
        GROUP_NAME,
        "count_rust_x79_x28_x2a_x77_1942948603e07cca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1942948603e07cca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1942948603e07cca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1942948603e07cca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1942948603e07cca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1942948603e07cca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1942948603e07cca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1942948603e07cca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1942948603e07cca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1942948603e07cca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1942948603e07cca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1942948603e07cca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1942948603e07cca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1942948603e07cca)]
    fn rust_1942948603e07cca(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1942948603e07cca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1942948603e07cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1942948603E07CCA,
        GROUP_NAME,
        "count_rust_x79_x28_x2a_x77_1942948603e07cca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1942948603e07cca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1942948603e07cca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1942948603e07cca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1942948603e07cca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1942948603e07cca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1942948603e07cca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1942948603e07cca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1942948603e07cca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1942948603e07cca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1942948603e07cca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1942948603e07cca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1942948603e07cca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1942948603e07cca)]
    fn reference_1942948603e07cca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1942948603e07cca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19cd123fa99edc0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19CD123FA99EDC0F,
        GROUP_NAME,
        "count_rust_p_l_p_n_19cd123fa99edc0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19cd123fa99edc0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19cd123fa99edc0f)]
    fn rust_19cd123fa99edc0f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19cd123fa99edc0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19cd123fa99edc0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19CD123FA99EDC0F,
        GROUP_NAME,
        "count_rust_p_l_p_n_19cd123fa99edc0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19cd123fa99edc0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19cd123fa99edc0f)]
    fn reference_19cd123fa99edc0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19cd123fa99edc0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a2baa6b810e0117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A2BAA6B810E0117,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1a2baa6b810e0117"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a2baa6b810e0117)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a2baa6b810e0117)]
    fn rust_1a2baa6b810e0117(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a2baa6b810e0117"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a2baa6b810e0117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A2BAA6B810E0117,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1a2baa6b810e0117"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a2baa6b810e0117)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a2baa6b810e0117)]
    fn reference_1a2baa6b810e0117(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a2baa6b810e0117"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f895735fcbf3a34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F895735FCBF3A34,
        GROUP_NAME,
        "count_rust_p_z_p_s_1f895735fcbf3a34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f895735fcbf3a34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f895735fcbf3a34)]
    fn rust_1f895735fcbf3a34(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f895735fcbf3a34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f895735fcbf3a34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F895735FCBF3A34,
        GROUP_NAME,
        "count_rust_p_z_p_s_1f895735fcbf3a34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f895735fcbf3a34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f895735fcbf3a34)]
    fn reference_1f895735fcbf3a34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f895735fcbf3a34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28bcdd09b2c901ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28BCDD09B2C901FF,
        GROUP_NAME,
        "count_rust_a_z0_9_28bcdd09b2c901ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28bcdd09b2c901ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28bcdd09b2c901ff)]
    fn rust_28bcdd09b2c901ff(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28bcdd09b2c901ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28bcdd09b2c901ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28BCDD09B2C901FF,
        GROUP_NAME,
        "count_rust_a_z0_9_28bcdd09b2c901ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28bcdd09b2c901ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28bcdd09b2c901ff)]
    fn reference_28bcdd09b2c901ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28bcdd09b2c901ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dd67956be6abd81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DD67956BE6ABD81,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2dd67956be6abd81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dd67956be6abd81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dd67956be6abd81)]
    fn rust_2dd67956be6abd81(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dd67956be6abd81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dd67956be6abd81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DD67956BE6ABD81,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2dd67956be6abd81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dd67956be6abd81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dd67956be6abd81)]
    fn reference_2dd67956be6abd81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dd67956be6abd81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_315499a86f01566c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_315499A86F01566C,
        GROUP_NAME,
        "count_rust_a_z0_9_x80_315499a86f01566c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_315499a86f01566c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_315499a86f01566c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_315499a86f01566c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_315499a86f01566c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_315499a86f01566c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_315499a86f01566c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_315499a86f01566c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_315499a86f01566c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_315499a86f01566c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_315499a86f01566c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_315499a86f01566c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_315499a86f01566c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_315499a86f01566c)]
    fn rust_315499a86f01566c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_315499a86f01566c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_315499a86f01566c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_315499A86F01566C,
        GROUP_NAME,
        "count_rust_a_z0_9_x80_315499a86f01566c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_315499a86f01566c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_315499a86f01566c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_315499a86f01566c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_315499a86f01566c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_315499a86f01566c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_315499a86f01566c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_315499a86f01566c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_315499a86f01566c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_315499a86f01566c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_315499a86f01566c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_315499a86f01566c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_315499a86f01566c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_315499a86f01566c)]
    fn reference_315499a86f01566c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_315499a86f01566c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3350a0fd5f86ba79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3350A0FD5F86BA79,
        GROUP_NAME,
        "count_rust_a_za_z_0_3350a0fd5f86ba79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3350a0fd5f86ba79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3350a0fd5f86ba79)]
    fn rust_3350a0fd5f86ba79(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3350a0fd5f86ba79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3350a0fd5f86ba79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3350A0FD5F86BA79,
        GROUP_NAME,
        "count_rust_a_za_z_0_3350a0fd5f86ba79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3350a0fd5f86ba79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3350a0fd5f86ba79)]
    fn reference_3350a0fd5f86ba79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3350a0fd5f86ba79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38291b9908a95096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38291B9908A95096,
        GROUP_NAME,
        "count_rust_a_za_z0_9_38291b9908a95096"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38291b9908a95096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38291b9908a95096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38291b9908a95096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38291b9908a95096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38291b9908a95096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38291b9908a95096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38291b9908a95096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38291b9908a95096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38291b9908a95096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38291b9908a95096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38291b9908a95096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38291b9908a95096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38291b9908a95096)]
    fn rust_38291b9908a95096(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38291b9908a95096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38291b9908a95096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38291B9908A95096,
        GROUP_NAME,
        "count_rust_a_za_z0_9_38291b9908a95096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38291b9908a95096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38291b9908a95096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38291b9908a95096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38291b9908a95096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38291b9908a95096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38291b9908a95096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38291b9908a95096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38291b9908a95096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38291b9908a95096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38291b9908a95096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38291b9908a95096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38291b9908a95096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38291b9908a95096)]
    fn reference_38291b9908a95096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38291b9908a95096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a7dff37ad207ea7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A7DFF37AD207EA7,
        GROUP_NAME,
        "count_rust_x_80_x_f7_3a7dff37ad207ea7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a7dff37ad207ea7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a7dff37ad207ea7)]
    fn rust_3a7dff37ad207ea7(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a7dff37ad207ea7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a7dff37ad207ea7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A7DFF37AD207EA7,
        GROUP_NAME,
        "count_rust_x_80_x_f7_3a7dff37ad207ea7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a7dff37ad207ea7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a7dff37ad207ea7)]
    fn reference_3a7dff37ad207ea7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a7dff37ad207ea7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44ed143a55fe8549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44ED143A55FE8549,
        GROUP_NAME,
        "count_rust_cdeijkuvgfb_44ed143a55fe8549"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44ed143a55fe8549)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44ed143a55fe8549)]
    fn rust_44ed143a55fe8549(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44ed143a55fe8549"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44ed143a55fe8549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44ED143A55FE8549,
        GROUP_NAME,
        "count_rust_cdeijkuvgfb_44ed143a55fe8549"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44ed143a55fe8549)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44ed143a55fe8549)]
    fn reference_44ed143a55fe8549(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44ed143a55fe8549"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_459bc1357daaa3f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_459BC1357DAAA3F9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_459bc1357daaa3f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_459bc1357daaa3f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_459bc1357daaa3f9)]
    fn rust_459bc1357daaa3f9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_459bc1357daaa3f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_459bc1357daaa3f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_459BC1357DAAA3F9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_459bc1357daaa3f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_459bc1357daaa3f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_459bc1357daaa3f9)]
    fn reference_459bc1357daaa3f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_459bc1357daaa3f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4893ae8bfa6cd5fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4893AE8BFA6CD5FD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4893ae8bfa6cd5fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4893ae8bfa6cd5fd)]
    fn rust_4893ae8bfa6cd5fd(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4893ae8bfa6cd5fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4893ae8bfa6cd5fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4893AE8BFA6CD5FD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4893ae8bfa6cd5fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4893ae8bfa6cd5fd)]
    fn reference_4893ae8bfa6cd5fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4893ae8bfa6cd5fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d33c5d385e5a07b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D33C5D385E5A07B,
        GROUP_NAME,
        "count_rust_x20_x7f_4d33c5d385e5a07b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d33c5d385e5a07b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d33c5d385e5a07b)]
    fn rust_4d33c5d385e5a07b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d33c5d385e5a07b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d33c5d385e5a07b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D33C5D385E5A07B,
        GROUP_NAME,
        "count_rust_x20_x7f_4d33c5d385e5a07b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d33c5d385e5a07b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d33c5d385e5a07b)]
    fn reference_4d33c5d385e5a07b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d33c5d385e5a07b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d3dc5d385edf500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D3DC5D385EDF500,
        GROUP_NAME,
        "count_rust_x20_x7e_4d3dc5d385edf500"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d3dc5d385edf500)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d3dc5d385edf500)]
    fn rust_4d3dc5d385edf500(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d3dc5d385edf500"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d3dc5d385edf500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D3DC5D385EDF500,
        GROUP_NAME,
        "count_rust_x20_x7e_4d3dc5d385edf500"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d3dc5d385edf500)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d3dc5d385edf500)]
    fn reference_4d3dc5d385edf500(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d3dc5d385edf500"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5132054db343c549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5132054DB343C549,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5132054db343c549"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5132054db343c549)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5132054db343c549)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5132054db343c549)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5132054db343c549)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5132054db343c549)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5132054db343c549)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5132054db343c549)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5132054db343c549)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5132054db343c549)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5132054db343c549)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5132054db343c549)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5132054db343c549)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5132054db343c549)]
    fn rust_5132054db343c549(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5132054db343c549"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5132054db343c549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5132054DB343C549,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5132054db343c549"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5132054db343c549)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5132054db343c549)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5132054db343c549)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5132054db343c549)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5132054db343c549)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5132054db343c549)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5132054db343c549)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5132054db343c549)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5132054db343c549)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5132054db343c549)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5132054db343c549)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5132054db343c549)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5132054db343c549)]
    fn reference_5132054db343c549(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5132054db343c549"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5df850359b3ca86c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5DF850359B3CA86C, GROUP_NAME, "count_rust_print_5df850359b3ca86c")]
    #[bench::empty(args = (0usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5df850359b3ca86c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5df850359b3ca86c)]
    fn rust_5df850359b3ca86c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5df850359b3ca86c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5df850359b3ca86c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DF850359B3CA86C,
        GROUP_NAME,
        "count_rust_print_5df850359b3ca86c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5df850359b3ca86c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5df850359b3ca86c)]
    fn reference_5df850359b3ca86c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5df850359b3ca86c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f0dd448676335da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F0DD448676335DA,
        GROUP_NAME,
        "count_rust_u061c_u200e_u200f_u202a_5f0dd448676335da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f0dd448676335da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f0dd448676335da)]
    fn rust_5f0dd448676335da(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f0dd448676335da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f0dd448676335da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F0DD448676335DA,
        GROUP_NAME,
        "count_rust_u061c_u200e_u200f_u202a_5f0dd448676335da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f0dd448676335da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f0dd448676335da)]
    fn reference_5f0dd448676335da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f0dd448676335da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_635ec5b3decb248b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_635EC5B3DECB248B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_635ec5b3decb248b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_635ec5b3decb248b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_635ec5b3decb248b)]
    fn rust_635ec5b3decb248b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_635ec5b3decb248b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_635ec5b3decb248b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_635EC5B3DECB248B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_635ec5b3decb248b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_635ec5b3decb248b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_635ec5b3decb248b)]
    fn reference_635ec5b3decb248b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_635ec5b3decb248b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65a7c837aaec5dea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65A7C837AAEC5DEA,
        GROUP_NAME,
        "count_pcre_word_65a7c837aaec5dea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::space_run(args = (8usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::alternating(args = (10usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65a7c837aaec5dea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65a7c837aaec5dea)]
    fn native_65a7c837aaec5dea(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65a7c837aaec5dea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65a7c837aaec5dea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65A7C837AAEC5DEA, GROUP_NAME, "count_rust_word_65a7c837aaec5dea")]
    #[bench::empty(args = (0usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65a7c837aaec5dea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65a7c837aaec5dea)]
    fn rust_65a7c837aaec5dea(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65a7c837aaec5dea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65a7c837aaec5dea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65A7C837AAEC5DEA,
        GROUP_NAME,
        "count_rust_word_65a7c837aaec5dea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65a7c837aaec5dea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65a7c837aaec5dea)]
    fn reference_65a7c837aaec5dea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65a7c837aaec5dea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_668adec2a69d5d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_668ADEC2A69D5D79,
        GROUP_NAME,
        "count_rust_pattern_668adec2a69d5d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_668adec2a69d5d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_668adec2a69d5d79)]
    fn rust_668adec2a69d5d79(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_668adec2a69d5d79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_668adec2a69d5d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_668ADEC2A69D5D79,
        GROUP_NAME,
        "count_rust_pattern_668adec2a69d5d79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_668adec2a69d5d79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_668adec2a69d5d79)]
    fn reference_668adec2a69d5d79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_668adec2a69d5d79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67e9df8323adfbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67E9DF8323ADFBCD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_67e9df8323adfbcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67e9df8323adfbcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67e9df8323adfbcd)]
    fn rust_67e9df8323adfbcd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67e9df8323adfbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67e9df8323adfbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67E9DF8323ADFBCD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_67e9df8323adfbcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67e9df8323adfbcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67e9df8323adfbcd)]
    fn reference_67e9df8323adfbcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67e9df8323adfbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6828e496d84698f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6828E496D84698F5,
        GROUP_NAME,
        "count_rust_a_za_z_q_6828e496d84698f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6828e496d84698f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6828e496d84698f5)]
    fn rust_6828e496d84698f5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6828e496d84698f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6828e496d84698f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6828E496D84698F5,
        GROUP_NAME,
        "count_rust_a_za_z_q_6828e496d84698f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6828e496d84698f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6828e496d84698f5)]
    fn reference_6828e496d84698f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6828e496d84698f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a060f739c7ec008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A060F739C7EC008,
        GROUP_NAME,
        "count_rust_x20_x7e_t_6a060f739c7ec008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a060f739c7ec008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a060f739c7ec008)]
    fn rust_6a060f739c7ec008(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a060f739c7ec008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a060f739c7ec008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A060F739C7EC008,
        GROUP_NAME,
        "count_rust_x20_x7e_t_6a060f739c7ec008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a060f739c7ec008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a060f739c7ec008)]
    fn reference_6a060f739c7ec008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a060f739c7ec008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bc6ee809c8ac19b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BC6EE809C8AC19B,
        GROUP_NAME,
        "count_rust_x00_x23_x25_x2f_6bc6ee809c8ac19b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bc6ee809c8ac19b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bc6ee809c8ac19b)]
    fn rust_6bc6ee809c8ac19b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bc6ee809c8ac19b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bc6ee809c8ac19b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BC6EE809C8AC19B,
        GROUP_NAME,
        "count_rust_x00_x23_x25_x2f_6bc6ee809c8ac19b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bc6ee809c8ac19b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bc6ee809c8ac19b)]
    fn reference_6bc6ee809c8ac19b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bc6ee809c8ac19b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6be24625f073ca85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BE24625F073CA85,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6be24625f073ca85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6be24625f073ca85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6be24625f073ca85)]
    fn rust_6be24625f073ca85(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6be24625f073ca85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6be24625f073ca85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BE24625F073CA85,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6be24625f073ca85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6be24625f073ca85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6be24625f073ca85)]
    fn reference_6be24625f073ca85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6be24625f073ca85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_726827291138deb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_726827291138DEB7,
        GROUP_NAME,
        "count_rust_a_z0_9_726827291138deb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_726827291138deb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_726827291138deb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_726827291138deb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_726827291138deb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_726827291138deb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_726827291138deb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_726827291138deb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_726827291138deb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_726827291138deb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_726827291138deb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_726827291138deb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_726827291138deb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_726827291138deb7)]
    fn rust_726827291138deb7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_726827291138deb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_726827291138deb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_726827291138DEB7,
        GROUP_NAME,
        "count_rust_a_z0_9_726827291138deb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_726827291138deb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_726827291138deb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_726827291138deb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_726827291138deb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_726827291138deb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_726827291138deb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_726827291138deb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_726827291138deb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_726827291138deb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_726827291138deb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_726827291138deb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_726827291138deb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_726827291138deb7)]
    fn reference_726827291138deb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_726827291138deb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_766440e6d83d6019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_766440E6D83D6019,
        GROUP_NAME,
        "count_rust_a_za_z0_9_766440e6d83d6019"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::space_run(args = (8usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::alternating(args = (10usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_766440e6d83d6019)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_766440e6d83d6019)]
    fn rust_766440e6d83d6019(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_766440e6d83d6019"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_766440e6d83d6019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_766440E6D83D6019,
        GROUP_NAME,
        "count_rust_a_za_z0_9_766440e6d83d6019"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_766440e6d83d6019)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_766440e6d83d6019)]
    fn reference_766440e6d83d6019(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_766440e6d83d6019"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_782ee182df787afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_782EE182DF787AFA,
        GROUP_NAME,
        "count_rust_x_10000_x_10ffff_782ee182df787afa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_782ee182df787afa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_782ee182df787afa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_782ee182df787afa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_782ee182df787afa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_782ee182df787afa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_782ee182df787afa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_782ee182df787afa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_782ee182df787afa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_782ee182df787afa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_782ee182df787afa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_782ee182df787afa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_782ee182df787afa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_782ee182df787afa)]
    fn rust_782ee182df787afa(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_782ee182df787afa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_782ee182df787afa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_782EE182DF787AFA,
        GROUP_NAME,
        "count_rust_x_10000_x_10ffff_782ee182df787afa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_782ee182df787afa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_782ee182df787afa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_782ee182df787afa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_782ee182df787afa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_782ee182df787afa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_782ee182df787afa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_782ee182df787afa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_782ee182df787afa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_782ee182df787afa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_782ee182df787afa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_782ee182df787afa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_782ee182df787afa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_782ee182df787afa)]
    fn reference_782ee182df787afa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_782ee182df787afa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79d222c283026c7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79D222C283026C7D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_79d222c283026c7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79d222c283026c7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79d222c283026c7d)]
    fn rust_79d222c283026c7d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79d222c283026c7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79d222c283026c7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79D222C283026C7D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_79d222c283026c7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79d222c283026c7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79d222c283026c7d)]
    fn reference_79d222c283026c7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79d222c283026c7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b37b0aa91bed09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B37B0AA91BED09B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7b37b0aa91bed09b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b37b0aa91bed09b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b37b0aa91bed09b)]
    fn rust_7b37b0aa91bed09b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b37b0aa91bed09b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b37b0aa91bed09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B37B0AA91BED09B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7b37b0aa91bed09b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b37b0aa91bed09b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b37b0aa91bed09b)]
    fn reference_7b37b0aa91bed09b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b37b0aa91bed09b"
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
                criterion::BenchmarkId::new(RUST_1798207C987AC31A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1798207c987ac31a(regime);
                    bencher.iter(|| rust_1798207c987ac31a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1798207C987AC31A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1798207c987ac31a(regime);
                    bencher.iter(|| reference_1798207c987ac31a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1942948603E07CCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1942948603e07cca(regime);
                    bencher.iter(|| rust_1942948603e07cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1942948603E07CCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1942948603e07cca(regime);
                    bencher.iter(|| reference_1942948603e07cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19CD123FA99EDC0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19cd123fa99edc0f(regime);
                    bencher.iter(|| rust_19cd123fa99edc0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19CD123FA99EDC0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19cd123fa99edc0f(regime);
                    bencher.iter(|| reference_19cd123fa99edc0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A2BAA6B810E0117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a2baa6b810e0117(regime);
                    bencher.iter(|| rust_1a2baa6b810e0117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A2BAA6B810E0117.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a2baa6b810e0117(regime);
                    bencher.iter(|| reference_1a2baa6b810e0117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F895735FCBF3A34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f895735fcbf3a34(regime);
                    bencher.iter(|| rust_1f895735fcbf3a34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F895735FCBF3A34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f895735fcbf3a34(regime);
                    bencher.iter(|| reference_1f895735fcbf3a34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28BCDD09B2C901FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28bcdd09b2c901ff(regime);
                    bencher.iter(|| rust_28bcdd09b2c901ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28BCDD09B2C901FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28bcdd09b2c901ff(regime);
                    bencher.iter(|| reference_28bcdd09b2c901ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DD67956BE6ABD81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dd67956be6abd81(regime);
                    bencher.iter(|| rust_2dd67956be6abd81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DD67956BE6ABD81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dd67956be6abd81(regime);
                    bencher.iter(|| reference_2dd67956be6abd81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_315499A86F01566C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_315499a86f01566c(regime);
                    bencher.iter(|| rust_315499a86f01566c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_315499A86F01566C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_315499a86f01566c(regime);
                    bencher.iter(|| reference_315499a86f01566c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3350A0FD5F86BA79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3350a0fd5f86ba79(regime);
                    bencher.iter(|| rust_3350a0fd5f86ba79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3350A0FD5F86BA79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3350a0fd5f86ba79(regime);
                    bencher.iter(|| reference_3350a0fd5f86ba79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38291B9908A95096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38291b9908a95096(regime);
                    bencher.iter(|| rust_38291b9908a95096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38291B9908A95096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38291b9908a95096(regime);
                    bencher.iter(|| reference_38291b9908a95096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A7DFF37AD207EA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a7dff37ad207ea7(regime);
                    bencher.iter(|| rust_3a7dff37ad207ea7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A7DFF37AD207EA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a7dff37ad207ea7(regime);
                    bencher.iter(|| reference_3a7dff37ad207ea7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44ED143A55FE8549.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44ed143a55fe8549(regime);
                    bencher.iter(|| rust_44ed143a55fe8549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44ED143A55FE8549.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44ed143a55fe8549(regime);
                    bencher.iter(|| reference_44ed143a55fe8549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_459BC1357DAAA3F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_459bc1357daaa3f9(regime);
                    bencher.iter(|| rust_459bc1357daaa3f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_459BC1357DAAA3F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_459bc1357daaa3f9(regime);
                    bencher.iter(|| reference_459bc1357daaa3f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4893AE8BFA6CD5FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4893ae8bfa6cd5fd(regime);
                    bencher.iter(|| rust_4893ae8bfa6cd5fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4893AE8BFA6CD5FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4893ae8bfa6cd5fd(regime);
                    bencher.iter(|| reference_4893ae8bfa6cd5fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D33C5D385E5A07B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d33c5d385e5a07b(regime);
                    bencher.iter(|| rust_4d33c5d385e5a07b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D33C5D385E5A07B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d33c5d385e5a07b(regime);
                    bencher.iter(|| reference_4d33c5d385e5a07b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D3DC5D385EDF500.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d3dc5d385edf500(regime);
                    bencher.iter(|| rust_4d3dc5d385edf500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D3DC5D385EDF500.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d3dc5d385edf500(regime);
                    bencher.iter(|| reference_4d3dc5d385edf500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5132054DB343C549.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5132054db343c549(regime);
                    bencher.iter(|| rust_5132054db343c549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5132054DB343C549.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5132054db343c549(regime);
                    bencher.iter(|| reference_5132054db343c549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DF850359B3CA86C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5df850359b3ca86c(regime);
                    bencher.iter(|| rust_5df850359b3ca86c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DF850359B3CA86C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5df850359b3ca86c(regime);
                    bencher.iter(|| reference_5df850359b3ca86c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F0DD448676335DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f0dd448676335da(regime);
                    bencher.iter(|| rust_5f0dd448676335da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F0DD448676335DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f0dd448676335da(regime);
                    bencher.iter(|| reference_5f0dd448676335da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_635EC5B3DECB248B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_635ec5b3decb248b(regime);
                    bencher.iter(|| rust_635ec5b3decb248b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_635EC5B3DECB248B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_635ec5b3decb248b(regime);
                    bencher.iter(|| reference_635ec5b3decb248b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65A7C837AAEC5DEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65a7c837aaec5dea(regime);
                    bencher.iter(|| native_65a7c837aaec5dea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65A7C837AAEC5DEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65a7c837aaec5dea(regime);
                    bencher.iter(|| rust_65a7c837aaec5dea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65A7C837AAEC5DEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65a7c837aaec5dea(regime);
                    bencher.iter(|| reference_65a7c837aaec5dea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_668ADEC2A69D5D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_668adec2a69d5d79(regime);
                    bencher.iter(|| rust_668adec2a69d5d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_668ADEC2A69D5D79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_668adec2a69d5d79(regime);
                    bencher.iter(|| reference_668adec2a69d5d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67E9DF8323ADFBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67e9df8323adfbcd(regime);
                    bencher.iter(|| rust_67e9df8323adfbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67E9DF8323ADFBCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67e9df8323adfbcd(regime);
                    bencher.iter(|| reference_67e9df8323adfbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6828E496D84698F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6828e496d84698f5(regime);
                    bencher.iter(|| rust_6828e496d84698f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6828E496D84698F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6828e496d84698f5(regime);
                    bencher.iter(|| reference_6828e496d84698f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A060F739C7EC008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a060f739c7ec008(regime);
                    bencher.iter(|| rust_6a060f739c7ec008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A060F739C7EC008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a060f739c7ec008(regime);
                    bencher.iter(|| reference_6a060f739c7ec008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BC6EE809C8AC19B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bc6ee809c8ac19b(regime);
                    bencher.iter(|| rust_6bc6ee809c8ac19b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BC6EE809C8AC19B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bc6ee809c8ac19b(regime);
                    bencher.iter(|| reference_6bc6ee809c8ac19b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BE24625F073CA85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6be24625f073ca85(regime);
                    bencher.iter(|| rust_6be24625f073ca85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BE24625F073CA85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6be24625f073ca85(regime);
                    bencher.iter(|| reference_6be24625f073ca85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_726827291138DEB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_726827291138deb7(regime);
                    bencher.iter(|| rust_726827291138deb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_726827291138DEB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_726827291138deb7(regime);
                    bencher.iter(|| reference_726827291138deb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_766440E6D83D6019.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_766440e6d83d6019(regime);
                    bencher.iter(|| rust_766440e6d83d6019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_766440E6D83D6019.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_766440e6d83d6019(regime);
                    bencher.iter(|| reference_766440e6d83d6019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_782EE182DF787AFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_782ee182df787afa(regime);
                    bencher.iter(|| rust_782ee182df787afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_782EE182DF787AFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_782ee182df787afa(regime);
                    bencher.iter(|| reference_782ee182df787afa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79D222C283026C7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79d222c283026c7d(regime);
                    bencher.iter(|| rust_79d222c283026c7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79D222C283026C7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79d222c283026c7d(regime);
                    bencher.iter(|| reference_79d222c283026c7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B37B0AA91BED09B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b37b0aa91bed09b(regime);
                    bencher.iter(|| rust_7b37b0aa91bed09b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B37B0AA91BED09B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b37b0aa91bed09b(regime);
                    bencher.iter(|| reference_7b37b0aa91bed09b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1798207C987AC31A , REFERENCE_1798207C987AC31A , RUST_1942948603E07CCA , REFERENCE_1942948603E07CCA , RUST_19CD123FA99EDC0F , REFERENCE_19CD123FA99EDC0F , RUST_1A2BAA6B810E0117 , REFERENCE_1A2BAA6B810E0117 , RUST_1F895735FCBF3A34 , REFERENCE_1F895735FCBF3A34 , RUST_28BCDD09B2C901FF , REFERENCE_28BCDD09B2C901FF , RUST_2DD67956BE6ABD81 , REFERENCE_2DD67956BE6ABD81 , RUST_315499A86F01566C , REFERENCE_315499A86F01566C , RUST_3350A0FD5F86BA79 , REFERENCE_3350A0FD5F86BA79 , RUST_38291B9908A95096 , REFERENCE_38291B9908A95096 , RUST_3A7DFF37AD207EA7 , REFERENCE_3A7DFF37AD207EA7 , RUST_44ED143A55FE8549 , REFERENCE_44ED143A55FE8549 , RUST_459BC1357DAAA3F9 , REFERENCE_459BC1357DAAA3F9 , RUST_4893AE8BFA6CD5FD , REFERENCE_4893AE8BFA6CD5FD , RUST_4D33C5D385E5A07B , REFERENCE_4D33C5D385E5A07B , RUST_4D3DC5D385EDF500 , REFERENCE_4D3DC5D385EDF500 , RUST_5132054DB343C549 , REFERENCE_5132054DB343C549 , RUST_5DF850359B3CA86C , REFERENCE_5DF850359B3CA86C , RUST_5F0DD448676335DA , REFERENCE_5F0DD448676335DA , RUST_635EC5B3DECB248B , REFERENCE_635EC5B3DECB248B , NATIVE_65A7C837AAEC5DEA , RUST_65A7C837AAEC5DEA , REFERENCE_65A7C837AAEC5DEA , RUST_668ADEC2A69D5D79 , REFERENCE_668ADEC2A69D5D79 , RUST_67E9DF8323ADFBCD , REFERENCE_67E9DF8323ADFBCD , RUST_6828E496D84698F5 , REFERENCE_6828E496D84698F5 , RUST_6A060F739C7EC008 , REFERENCE_6A060F739C7EC008 , RUST_6BC6EE809C8AC19B , REFERENCE_6BC6EE809C8AC19B , RUST_6BE24625F073CA85 , REFERENCE_6BE24625F073CA85 , RUST_726827291138DEB7 , REFERENCE_726827291138DEB7 , RUST_766440E6D83D6019 , REFERENCE_766440E6D83D6019 , RUST_782EE182DF787AFA , REFERENCE_782EE182DF787AFA , RUST_79D222C283026C7D , REFERENCE_79D222C283026C7D , RUST_7B37B0AA91BED09B , REFERENCE_7B37B0AA91BED09B] , } , } ,);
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
