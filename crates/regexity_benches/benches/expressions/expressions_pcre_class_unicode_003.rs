//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_unicode_003";
regexity::regex!(Native0, "[^a-zA-Z_0-9]", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^a-zA-Z_0-9]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^a-zA-Z0-9@_\\-.]", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^a-zA-Z0-9@_\\-.]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^0-9a-zA-Z]", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^0-9a-zA-Z]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^a-zA-Z0-9_$\\.]", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^a-zA-Z0-9_$\\.]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[^ACGTacgtNnXx\\-\\.]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[^ACGTacgtNnXx\\-\\.]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[^a-zA-Z0-9,\\._]", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[^a-zA-Z0-9,\\._]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[\\u02b9\\u02bb\\u02bc\\u02bd\\u02c8\\u2018\\u2019\\u201b\\u2032\\uff07]",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[\\u02b9\\u02bb\\u02bc\\u02bd\\u02c8\\u2018\\u2019\\u201b\\u2032\\uff07]",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[\\p{Cc}&&[^\\t\\n\\r]]", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[\\p{Cc}&&[^\\t\\n\\r]]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^bkmgtpezy]", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^bkmgtpezy]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[^\\P{C}\\n\\r\\t]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[^\\P{C}\\n\\r\\t]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\p{Space_Separator}", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\p{Space_Separator}", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x80-\\x9F]",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x80-\\x9F]",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^\\p{L}\\p{Nl}_]", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^\\p{L}\\p{Nl}_]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[^a-zA-Z0-9_.(),;@+ -]", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[^a-zA-Z0-9_.(),;@+ -]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^a-zA-Z0-9.:-]", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^a-zA-Z0-9.:-]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[^0-9a-zA-Z.,:\\-_+ ]", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[^0-9a-zA-Z.,:\\-_+ ]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "[\\p{Han}\\p{Hiragana}\\p{Katakana}\\p{Thai}]",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "[\\p{Han}\\p{Hiragana}\\p{Katakana}\\p{Thai}]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[^a-z0-9 _.\\-@]", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[^a-z0-9 _.\\-@]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "[\\x00-\\x08\\x10-\\x19\\x7F-\\xFF\\r\\n]",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "[\\x00-\\x08\\x10-\\x19\\x7F-\\xFF\\r\\n]",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[^A-Za-z/, ]", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^A-Za-z/, ]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^\\?\\%\\\\\\/\\:\\*\\w]", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^\\?\\%\\\\\\/\\:\\*\\w]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^a-zA-Z0-9()]", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^a-zA-Z0-9()]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^0-9a-fA-F:., ]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^0-9a-fA-F:., ]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\p{Bidi Control}", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\p{Bidi Control}", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^[:ascii:]]", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^[:ascii:]]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[^ATGCNatgcn]", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^ATGCNatgcn]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[^A-Za-z0-9\\-_.!~*'()]", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[^A-Za-z0-9\\-_.!~*'()]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "[^a-z0-9-~+_.?#=&;,/:%!*\\[\\]()@]",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^a-z0-9-~+_.?#=&;,/:%!*\\[\\]()@]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[\\p{M}\\p{Cf}]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[\\p{M}\\p{Cf}]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[^A-Za-z\\.\\-]", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[^A-Za-z\\.\\-]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^a-zA-Z\\(:;]", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^a-zA-Z\\(:;]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^\\x00-\\x7F]", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^\\x00-\\x7F]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6110usize,
        id: "805991296d96f7f4",
        pattern: "[^a-zA-Z_0-9]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/includes/install.core.inc",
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
        index: 6092usize,
        id: "84953d0bb76bda69",
        pattern: "[^a-zA-Z0-9@_\\-.]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Mail/Plugin/Mail/PhpMail.php",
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
        index: 5916usize,
        id: "85a293f81bdee9c1",
        pattern: "[^0-9a-zA-Z]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/send.php",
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
        index: 6096usize,
        id: "85f0a85369f7121e",
        pattern: "[^a-zA-Z0-9_$\\.]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-date-query.php",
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
        index: 5954usize,
        id: "896924b0dd29d0b0",
        pattern: "[^ACGTacgtNnXx\\-\\.]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Matrix/PSM/IO/meme.pm",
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
        index: 6078usize,
        id: "8bdf12db30c55de8",
        pattern: "[^a-zA-Z0-9,\\._]",
        engine: "PHP PCRE2",
        url: "https://github.com/twigphp/Twig/blob/e50f9805421027b3873a1ef05989059f58fe6513/src/Runtime/EscaperRuntime.php",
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
        index: 5778usize,
        id: "9136847b592af4a6",
        pattern: "[\\u02b9\\u02bb\\u02bc\\u02bd\\u02c8\\u2018\\u2019\\u201b\\u2032\\uff07]",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 5696usize,
        id: "94d4b19beaa27187",
        pattern: "[\\p{Cc}&&[^\\t\\n\\r]]",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/unicode.rb",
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
        index: 6115usize,
        id: "99dc04df096d93f2",
        pattern: "[^bkmgtpezy]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/Bytes.php",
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
        index: 5970usize,
        id: "9a9b39a1a6c96bc0",
        pattern: "[^\\P{C}\\n\\r\\t]",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttachmentObjectBuilder.php",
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
        index: 8123usize,
        id: "9f5b23b68fb31223",
        pattern: "\\p{Space_Separator}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/unicode.rb",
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
        index: 5802usize,
        id: "a0a7f906d8152d18",
        pattern: "[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x80-\\x9F]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Display/Results.php",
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
        index: 5992usize,
        id: "a6d9c6f7279ef3bc",
        pattern: "[^\\p{L}\\p{Nl}_]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Plugins/Export/ExportCodegen.php",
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
        index: 6099usize,
        id: "a89cbe601f688cce",
        pattern: "[^a-zA-Z0-9_.(),;@+ -]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_output.php",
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
        index: 6085usize,
        id: "a9f9fd52bd790944",
        pattern: "[^a-zA-Z0-9.:-]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 5913usize,
        id: "aae8548e6eec0310",
        pattern: "[^0-9a-zA-Z.,:\\-_+ ]",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/dsl/version.rb",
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
        index: 5698usize,
        id: "ad53b2ad24f845eb",
        pattern: "[\\p{Han}\\p{Hiragana}\\p{Katakana}\\p{Thai}]",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/plugins/discourse-ai/lib/agents/tools/read_post.rb",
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
        index: 6049usize,
        id: "adbea1decb94ebdf",
        pattern: "[^a-z0-9 _.\\-@]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 5806usize,
        id: "b25f6288d73d8b8a",
        pattern: "[\\x00-\\x08\\x10-\\x19\\x7F-\\xFF\\r\\n]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Header/AbstractHeader.php",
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
        index: 5932usize,
        id: "b6873ddd774db740",
        pattern: "[^A-Za-z/, ]",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/migration/department_name.rb",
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
        index: 5969usize,
        id: "b8c8d9dbeb42f425",
        pattern: "[^\\?\\%\\\\\\/\\:\\*\\w]",
        engine: "Ruby Onigmo",
        url: "https://github.com/github-linguist/linguist/blob/8c837ad4158385a01d394238e185592f6687ac20/samples/Ruby/sinatra.rb",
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
        index: 6075usize,
        id: "b9a0b6c8fc7eeccc",
        pattern: "[^a-zA-Z0-9()]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_install.php",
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
        index: 5911usize,
        id: "bd61b8f4f89fa21d",
        pattern: "[^0-9a-fA-F:., ]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/comment.php",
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
        index: 8108usize,
        id: "c02251966f35a038",
        pattern: "\\p{Bidi Control}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/unicode.rb",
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
        index: 5961usize,
        id: "c48154b11f7f84f4",
        pattern: "[^[:ascii:]]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 5955usize,
        id: "cd4897da3a91cea1",
        pattern: "[^ATGCNatgcn]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Primer/Feature.pm",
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
        index: 5940usize,
        id: "ce699b699782c67e",
        pattern: "[^A-Za-z0-9\\-_.!~*'()]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/Escape.pm",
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
        index: 6054usize,
        id: "d30fa450a667dbea",
        pattern: "[^a-z0-9-~+_.?#=&;,/:%!*\\[\\]()@]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pluggable.php",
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
        index: 5704usize,
        id: "d67bd6d4d0d26f61",
        pattern: "[\\p{M}\\p{Cf}]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Ansi/AnsiUtils.php",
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
        index: 5953usize,
        id: "d6a79ebe4235e050",
        pattern: "[^A-Za-z\\.\\-]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/mase.pm",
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
        index: 6104usize,
        id: "db768a7d1b583f5e",
        pattern: "[^a-zA-Z\\(:;]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 6031usize,
        id: "ddf8e2e36b1a62a9",
        pattern: "[^\\x00-\\x7F]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Encoder/IdnAddressEncoder.php",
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
    fn setup_rust_805991296d96f7f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_805991296D96F7F4,
        GROUP_NAME,
        "count_rust_a_za_z_0_805991296d96f7f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_805991296d96f7f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_805991296d96f7f4)]
    fn rust_805991296d96f7f4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_805991296d96f7f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_805991296d96f7f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_805991296D96F7F4,
        GROUP_NAME,
        "count_rust_a_za_z_0_805991296d96f7f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_805991296d96f7f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_805991296d96f7f4)]
    fn reference_805991296d96f7f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_805991296d96f7f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84953d0bb76bda69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84953D0BB76BDA69,
        GROUP_NAME,
        "count_rust_a_za_z0_9_84953d0bb76bda69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84953d0bb76bda69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84953d0bb76bda69)]
    fn rust_84953d0bb76bda69(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84953d0bb76bda69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84953d0bb76bda69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84953D0BB76BDA69,
        GROUP_NAME,
        "count_rust_a_za_z0_9_84953d0bb76bda69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84953d0bb76bda69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84953d0bb76bda69)]
    fn reference_84953d0bb76bda69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84953d0bb76bda69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85a293f81bdee9c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85A293F81BDEE9C1,
        GROUP_NAME,
        "count_rust_0_9a_za_z_85a293f81bdee9c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85a293f81bdee9c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85a293f81bdee9c1)]
    fn rust_85a293f81bdee9c1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85a293f81bdee9c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85a293f81bdee9c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85A293F81BDEE9C1,
        GROUP_NAME,
        "count_rust_0_9a_za_z_85a293f81bdee9c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85a293f81bdee9c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85a293f81bdee9c1)]
    fn reference_85a293f81bdee9c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85a293f81bdee9c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85f0a85369f7121e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85F0A85369F7121E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_85f0a85369f7121e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85f0a85369f7121e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85f0a85369f7121e)]
    fn rust_85f0a85369f7121e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85f0a85369f7121e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85f0a85369f7121e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85F0A85369F7121E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_85f0a85369f7121e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85f0a85369f7121e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85f0a85369f7121e)]
    fn reference_85f0a85369f7121e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85f0a85369f7121e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_896924b0dd29d0b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_896924B0DD29D0B0,
        GROUP_NAME,
        "count_rust_acgtacgtnnxx_896924b0dd29d0b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_896924b0dd29d0b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_896924b0dd29d0b0)]
    fn rust_896924b0dd29d0b0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_896924b0dd29d0b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_896924b0dd29d0b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_896924B0DD29D0B0,
        GROUP_NAME,
        "count_rust_acgtacgtnnxx_896924b0dd29d0b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_896924b0dd29d0b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_896924b0dd29d0b0)]
    fn reference_896924b0dd29d0b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_896924b0dd29d0b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bdf12db30c55de8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BDF12DB30C55DE8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8bdf12db30c55de8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bdf12db30c55de8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bdf12db30c55de8)]
    fn rust_8bdf12db30c55de8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bdf12db30c55de8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bdf12db30c55de8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BDF12DB30C55DE8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8bdf12db30c55de8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bdf12db30c55de8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bdf12db30c55de8)]
    fn reference_8bdf12db30c55de8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bdf12db30c55de8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9136847b592af4a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9136847B592AF4A6,
        GROUP_NAME,
        "count_rust_u02b9_u02bb_u02bc_u02bd_9136847b592af4a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9136847b592af4a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9136847b592af4a6)]
    fn rust_9136847b592af4a6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9136847b592af4a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9136847b592af4a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9136847B592AF4A6,
        GROUP_NAME,
        "count_rust_u02b9_u02bb_u02bc_u02bd_9136847b592af4a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9136847b592af4a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9136847b592af4a6)]
    fn reference_9136847b592af4a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9136847b592af4a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94d4b19beaa27187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94D4B19BEAA27187,
        GROUP_NAME,
        "count_pcre_p_cc_t_n_94d4b19beaa27187"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::space_run(args = (8usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::alternating(args = (10usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94d4b19beaa27187)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94d4b19beaa27187)]
    fn native_94d4b19beaa27187(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94d4b19beaa27187"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94d4b19beaa27187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94D4B19BEAA27187,
        GROUP_NAME,
        "count_rust_p_cc_t_n_94d4b19beaa27187"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94d4b19beaa27187)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94d4b19beaa27187)]
    fn rust_94d4b19beaa27187(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94d4b19beaa27187"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94d4b19beaa27187(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94D4B19BEAA27187,
        GROUP_NAME,
        "count_rust_p_cc_t_n_94d4b19beaa27187"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94d4b19beaa27187)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94d4b19beaa27187)]
    fn reference_94d4b19beaa27187(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94d4b19beaa27187"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99dc04df096d93f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99DC04DF096D93F2,
        GROUP_NAME,
        "count_rust_bkmgtpezy_99dc04df096d93f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99dc04df096d93f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99dc04df096d93f2)]
    fn rust_99dc04df096d93f2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99dc04df096d93f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99dc04df096d93f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99DC04DF096D93F2,
        GROUP_NAME,
        "count_rust_bkmgtpezy_99dc04df096d93f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99dc04df096d93f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99dc04df096d93f2)]
    fn reference_99dc04df096d93f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99dc04df096d93f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a9b39a1a6c96bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A9B39A1A6C96BC0,
        GROUP_NAME,
        "count_rust_p_c_n_r_9a9b39a1a6c96bc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a9b39a1a6c96bc0)]
    fn rust_9a9b39a1a6c96bc0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a9b39a1a6c96bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a9b39a1a6c96bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A9B39A1A6C96BC0,
        GROUP_NAME,
        "count_rust_p_c_n_r_9a9b39a1a6c96bc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a9b39a1a6c96bc0)]
    fn reference_9a9b39a1a6c96bc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a9b39a1a6c96bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f5b23b68fb31223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F5B23B68FB31223,
        GROUP_NAME,
        "count_rust_p_space_separator_9f5b23b68fb31223"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f5b23b68fb31223)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f5b23b68fb31223)]
    fn rust_9f5b23b68fb31223(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f5b23b68fb31223"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f5b23b68fb31223(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F5B23B68FB31223,
        GROUP_NAME,
        "count_rust_p_space_separator_9f5b23b68fb31223"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f5b23b68fb31223)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f5b23b68fb31223)]
    fn reference_9f5b23b68fb31223(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f5b23b68fb31223"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0a7f906d8152d18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0A7F906D8152D18,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_a0a7f906d8152d18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0a7f906d8152d18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0a7f906d8152d18)]
    fn rust_a0a7f906d8152d18(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0a7f906d8152d18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0a7f906d8152d18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0A7F906D8152D18,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_a0a7f906d8152d18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0a7f906d8152d18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0a7f906d8152d18)]
    fn reference_a0a7f906d8152d18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0a7f906d8152d18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6d9c6f7279ef3bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6D9C6F7279EF3BC,
        GROUP_NAME,
        "count_rust_p_l_p_nl_a6d9c6f7279ef3bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6d9c6f7279ef3bc)]
    fn rust_a6d9c6f7279ef3bc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6d9c6f7279ef3bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6d9c6f7279ef3bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6D9C6F7279EF3BC,
        GROUP_NAME,
        "count_rust_p_l_p_nl_a6d9c6f7279ef3bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6d9c6f7279ef3bc)]
    fn reference_a6d9c6f7279ef3bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6d9c6f7279ef3bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a89cbe601f688cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A89CBE601F688CCE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a89cbe601f688cce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a89cbe601f688cce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a89cbe601f688cce)]
    fn rust_a89cbe601f688cce(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a89cbe601f688cce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a89cbe601f688cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A89CBE601F688CCE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a89cbe601f688cce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a89cbe601f688cce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a89cbe601f688cce)]
    fn reference_a89cbe601f688cce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a89cbe601f688cce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9f9fd52bd790944(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9F9FD52BD790944,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a9f9fd52bd790944"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9f9fd52bd790944)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9f9fd52bd790944)]
    fn rust_a9f9fd52bd790944(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9f9fd52bd790944"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9f9fd52bd790944(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9F9FD52BD790944,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a9f9fd52bd790944"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9f9fd52bd790944)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9f9fd52bd790944)]
    fn reference_a9f9fd52bd790944(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9f9fd52bd790944"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aae8548e6eec0310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAE8548E6EEC0310,
        GROUP_NAME,
        "count_rust_0_9a_za_z_aae8548e6eec0310"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aae8548e6eec0310)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aae8548e6eec0310)]
    fn rust_aae8548e6eec0310(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aae8548e6eec0310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aae8548e6eec0310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAE8548E6EEC0310,
        GROUP_NAME,
        "count_rust_0_9a_za_z_aae8548e6eec0310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aae8548e6eec0310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aae8548e6eec0310)]
    fn reference_aae8548e6eec0310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aae8548e6eec0310"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad53b2ad24f845eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD53B2AD24F845EB,
        GROUP_NAME,
        "count_rust_p_han_p_hiragana_ad53b2ad24f845eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad53b2ad24f845eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad53b2ad24f845eb)]
    fn rust_ad53b2ad24f845eb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad53b2ad24f845eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad53b2ad24f845eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD53B2AD24F845EB,
        GROUP_NAME,
        "count_rust_p_han_p_hiragana_ad53b2ad24f845eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad53b2ad24f845eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad53b2ad24f845eb)]
    fn reference_ad53b2ad24f845eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad53b2ad24f845eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adbea1decb94ebdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADBEA1DECB94EBDF,
        GROUP_NAME,
        "count_rust_a_z0_9_adbea1decb94ebdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adbea1decb94ebdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adbea1decb94ebdf)]
    fn rust_adbea1decb94ebdf(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adbea1decb94ebdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adbea1decb94ebdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADBEA1DECB94EBDF,
        GROUP_NAME,
        "count_rust_a_z0_9_adbea1decb94ebdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adbea1decb94ebdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adbea1decb94ebdf)]
    fn reference_adbea1decb94ebdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adbea1decb94ebdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b25f6288d73d8b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B25F6288D73D8B8A,
        GROUP_NAME,
        "count_rust_x00_x08_x10_x19_b25f6288d73d8b8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b25f6288d73d8b8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b25f6288d73d8b8a)]
    fn rust_b25f6288d73d8b8a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b25f6288d73d8b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b25f6288d73d8b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B25F6288D73D8B8A,
        GROUP_NAME,
        "count_rust_x00_x08_x10_x19_b25f6288d73d8b8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b25f6288d73d8b8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b25f6288d73d8b8a)]
    fn reference_b25f6288d73d8b8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b25f6288d73d8b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6873ddd774db740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6873DDD774DB740,
        GROUP_NAME,
        "count_rust_a_za_z_b6873ddd774db740"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6873ddd774db740)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6873ddd774db740)]
    fn rust_b6873ddd774db740(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6873ddd774db740"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6873ddd774db740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6873DDD774DB740,
        GROUP_NAME,
        "count_rust_a_za_z_b6873ddd774db740"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6873ddd774db740)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6873ddd774db740)]
    fn reference_b6873ddd774db740(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6873ddd774db740"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8c8d9dbeb42f425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B8C8D9DBEB42F425, GROUP_NAME, "count_rust_w_b8c8d9dbeb42f425")]
    #[bench::empty(args = (0usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8c8d9dbeb42f425)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8c8d9dbeb42f425)]
    fn rust_b8c8d9dbeb42f425(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8c8d9dbeb42f425"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8c8d9dbeb42f425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8C8D9DBEB42F425,
        GROUP_NAME,
        "count_rust_w_b8c8d9dbeb42f425"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8c8d9dbeb42f425)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8c8d9dbeb42f425)]
    fn reference_b8c8d9dbeb42f425(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8c8d9dbeb42f425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9a0b6c8fc7eeccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9A0B6C8FC7EECCC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b9a0b6c8fc7eeccc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9a0b6c8fc7eeccc)]
    fn rust_b9a0b6c8fc7eeccc(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9a0b6c8fc7eeccc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9a0b6c8fc7eeccc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9A0B6C8FC7EECCC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b9a0b6c8fc7eeccc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9a0b6c8fc7eeccc)]
    fn reference_b9a0b6c8fc7eeccc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9a0b6c8fc7eeccc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd61b8f4f89fa21d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD61B8F4F89FA21D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_bd61b8f4f89fa21d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd61b8f4f89fa21d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd61b8f4f89fa21d)]
    fn rust_bd61b8f4f89fa21d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd61b8f4f89fa21d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd61b8f4f89fa21d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD61B8F4F89FA21D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_bd61b8f4f89fa21d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd61b8f4f89fa21d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd61b8f4f89fa21d)]
    fn reference_bd61b8f4f89fa21d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd61b8f4f89fa21d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c02251966f35a038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C02251966F35A038,
        GROUP_NAME,
        "count_rust_p_bidi_control_c02251966f35a038"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c02251966f35a038)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c02251966f35a038)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c02251966f35a038)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c02251966f35a038)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c02251966f35a038)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c02251966f35a038)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c02251966f35a038)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c02251966f35a038)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c02251966f35a038)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c02251966f35a038)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c02251966f35a038)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c02251966f35a038)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c02251966f35a038)]
    fn rust_c02251966f35a038(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c02251966f35a038"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c02251966f35a038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C02251966F35A038,
        GROUP_NAME,
        "count_rust_p_bidi_control_c02251966f35a038"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c02251966f35a038)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c02251966f35a038)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c02251966f35a038)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c02251966f35a038)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c02251966f35a038)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c02251966f35a038)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c02251966f35a038)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c02251966f35a038)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c02251966f35a038)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c02251966f35a038)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c02251966f35a038)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c02251966f35a038)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c02251966f35a038)]
    fn reference_c02251966f35a038(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c02251966f35a038"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c48154b11f7f84f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C48154B11F7F84F4, GROUP_NAME, "count_rust_ascii_c48154b11f7f84f4")]
    #[bench::empty(args = (0usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c48154b11f7f84f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c48154b11f7f84f4)]
    fn rust_c48154b11f7f84f4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c48154b11f7f84f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c48154b11f7f84f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C48154B11F7F84F4,
        GROUP_NAME,
        "count_rust_ascii_c48154b11f7f84f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c48154b11f7f84f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c48154b11f7f84f4)]
    fn reference_c48154b11f7f84f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c48154b11f7f84f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd4897da3a91cea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD4897DA3A91CEA1,
        GROUP_NAME,
        "count_rust_atgcnatgcn_cd4897da3a91cea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd4897da3a91cea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd4897da3a91cea1)]
    fn rust_cd4897da3a91cea1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd4897da3a91cea1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd4897da3a91cea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD4897DA3A91CEA1,
        GROUP_NAME,
        "count_rust_atgcnatgcn_cd4897da3a91cea1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd4897da3a91cea1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd4897da3a91cea1)]
    fn reference_cd4897da3a91cea1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd4897da3a91cea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce699b699782c67e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE699B699782C67E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ce699b699782c67e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce699b699782c67e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce699b699782c67e)]
    fn rust_ce699b699782c67e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce699b699782c67e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce699b699782c67e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE699B699782C67E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_ce699b699782c67e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce699b699782c67e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce699b699782c67e)]
    fn reference_ce699b699782c67e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce699b699782c67e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d30fa450a667dbea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D30FA450A667DBEA,
        GROUP_NAME,
        "count_rust_a_z0_9_d30fa450a667dbea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d30fa450a667dbea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d30fa450a667dbea)]
    fn rust_d30fa450a667dbea(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d30fa450a667dbea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d30fa450a667dbea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D30FA450A667DBEA,
        GROUP_NAME,
        "count_rust_a_z0_9_d30fa450a667dbea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d30fa450a667dbea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d30fa450a667dbea)]
    fn reference_d30fa450a667dbea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d30fa450a667dbea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d67bd6d4d0d26f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D67BD6D4D0D26F61,
        GROUP_NAME,
        "count_rust_p_m_p_cf_d67bd6d4d0d26f61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d67bd6d4d0d26f61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d67bd6d4d0d26f61)]
    fn rust_d67bd6d4d0d26f61(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d67bd6d4d0d26f61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d67bd6d4d0d26f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D67BD6D4D0D26F61,
        GROUP_NAME,
        "count_rust_p_m_p_cf_d67bd6d4d0d26f61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d67bd6d4d0d26f61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d67bd6d4d0d26f61)]
    fn reference_d67bd6d4d0d26f61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d67bd6d4d0d26f61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6a79ebe4235e050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6A79EBE4235E050,
        GROUP_NAME,
        "count_rust_a_za_z_d6a79ebe4235e050"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6a79ebe4235e050)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6a79ebe4235e050)]
    fn rust_d6a79ebe4235e050(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6a79ebe4235e050"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6a79ebe4235e050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6A79EBE4235E050,
        GROUP_NAME,
        "count_rust_a_za_z_d6a79ebe4235e050"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6a79ebe4235e050)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6a79ebe4235e050)]
    fn reference_d6a79ebe4235e050(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6a79ebe4235e050"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db768a7d1b583f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB768A7D1B583F5E,
        GROUP_NAME,
        "count_rust_a_za_z_db768a7d1b583f5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db768a7d1b583f5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db768a7d1b583f5e)]
    fn rust_db768a7d1b583f5e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db768a7d1b583f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db768a7d1b583f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB768A7D1B583F5E,
        GROUP_NAME,
        "count_rust_a_za_z_db768a7d1b583f5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db768a7d1b583f5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db768a7d1b583f5e)]
    fn reference_db768a7d1b583f5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db768a7d1b583f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddf8e2e36b1a62a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDF8E2E36B1A62A9,
        GROUP_NAME,
        "count_rust_x00_x7f_ddf8e2e36b1a62a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddf8e2e36b1a62a9)]
    fn rust_ddf8e2e36b1a62a9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddf8e2e36b1a62a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddf8e2e36b1a62a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDF8E2E36B1A62A9,
        GROUP_NAME,
        "count_rust_x00_x7f_ddf8e2e36b1a62a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddf8e2e36b1a62a9)]
    fn reference_ddf8e2e36b1a62a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddf8e2e36b1a62a9"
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
                criterion::BenchmarkId::new(RUST_805991296D96F7F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_805991296d96f7f4(regime);
                    bencher.iter(|| rust_805991296d96f7f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_805991296D96F7F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_805991296d96f7f4(regime);
                    bencher.iter(|| reference_805991296d96f7f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84953D0BB76BDA69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84953d0bb76bda69(regime);
                    bencher.iter(|| rust_84953d0bb76bda69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84953D0BB76BDA69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84953d0bb76bda69(regime);
                    bencher.iter(|| reference_84953d0bb76bda69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85A293F81BDEE9C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85a293f81bdee9c1(regime);
                    bencher.iter(|| rust_85a293f81bdee9c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85A293F81BDEE9C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85a293f81bdee9c1(regime);
                    bencher.iter(|| reference_85a293f81bdee9c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85F0A85369F7121E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85f0a85369f7121e(regime);
                    bencher.iter(|| rust_85f0a85369f7121e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85F0A85369F7121E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85f0a85369f7121e(regime);
                    bencher.iter(|| reference_85f0a85369f7121e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_896924B0DD29D0B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_896924b0dd29d0b0(regime);
                    bencher.iter(|| rust_896924b0dd29d0b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_896924B0DD29D0B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_896924b0dd29d0b0(regime);
                    bencher.iter(|| reference_896924b0dd29d0b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BDF12DB30C55DE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bdf12db30c55de8(regime);
                    bencher.iter(|| rust_8bdf12db30c55de8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BDF12DB30C55DE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bdf12db30c55de8(regime);
                    bencher.iter(|| reference_8bdf12db30c55de8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9136847B592AF4A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9136847b592af4a6(regime);
                    bencher.iter(|| rust_9136847b592af4a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9136847B592AF4A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9136847b592af4a6(regime);
                    bencher.iter(|| reference_9136847b592af4a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94D4B19BEAA27187.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94d4b19beaa27187(regime);
                    bencher.iter(|| native_94d4b19beaa27187(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94D4B19BEAA27187.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94d4b19beaa27187(regime);
                    bencher.iter(|| rust_94d4b19beaa27187(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94D4B19BEAA27187.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94d4b19beaa27187(regime);
                    bencher.iter(|| reference_94d4b19beaa27187(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99DC04DF096D93F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99dc04df096d93f2(regime);
                    bencher.iter(|| rust_99dc04df096d93f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99DC04DF096D93F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99dc04df096d93f2(regime);
                    bencher.iter(|| reference_99dc04df096d93f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A9B39A1A6C96BC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a9b39a1a6c96bc0(regime);
                    bencher.iter(|| rust_9a9b39a1a6c96bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A9B39A1A6C96BC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a9b39a1a6c96bc0(regime);
                    bencher.iter(|| reference_9a9b39a1a6c96bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F5B23B68FB31223.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f5b23b68fb31223(regime);
                    bencher.iter(|| rust_9f5b23b68fb31223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F5B23B68FB31223.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f5b23b68fb31223(regime);
                    bencher.iter(|| reference_9f5b23b68fb31223(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0A7F906D8152D18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0a7f906d8152d18(regime);
                    bencher.iter(|| rust_a0a7f906d8152d18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0A7F906D8152D18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0a7f906d8152d18(regime);
                    bencher.iter(|| reference_a0a7f906d8152d18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6D9C6F7279EF3BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6d9c6f7279ef3bc(regime);
                    bencher.iter(|| rust_a6d9c6f7279ef3bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6D9C6F7279EF3BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6d9c6f7279ef3bc(regime);
                    bencher.iter(|| reference_a6d9c6f7279ef3bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A89CBE601F688CCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a89cbe601f688cce(regime);
                    bencher.iter(|| rust_a89cbe601f688cce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A89CBE601F688CCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a89cbe601f688cce(regime);
                    bencher.iter(|| reference_a89cbe601f688cce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9F9FD52BD790944.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9f9fd52bd790944(regime);
                    bencher.iter(|| rust_a9f9fd52bd790944(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9F9FD52BD790944.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9f9fd52bd790944(regime);
                    bencher.iter(|| reference_a9f9fd52bd790944(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAE8548E6EEC0310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aae8548e6eec0310(regime);
                    bencher.iter(|| rust_aae8548e6eec0310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAE8548E6EEC0310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aae8548e6eec0310(regime);
                    bencher.iter(|| reference_aae8548e6eec0310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD53B2AD24F845EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad53b2ad24f845eb(regime);
                    bencher.iter(|| rust_ad53b2ad24f845eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD53B2AD24F845EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad53b2ad24f845eb(regime);
                    bencher.iter(|| reference_ad53b2ad24f845eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADBEA1DECB94EBDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adbea1decb94ebdf(regime);
                    bencher.iter(|| rust_adbea1decb94ebdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADBEA1DECB94EBDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adbea1decb94ebdf(regime);
                    bencher.iter(|| reference_adbea1decb94ebdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B25F6288D73D8B8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b25f6288d73d8b8a(regime);
                    bencher.iter(|| rust_b25f6288d73d8b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B25F6288D73D8B8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b25f6288d73d8b8a(regime);
                    bencher.iter(|| reference_b25f6288d73d8b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6873DDD774DB740.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6873ddd774db740(regime);
                    bencher.iter(|| rust_b6873ddd774db740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6873DDD774DB740.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6873ddd774db740(regime);
                    bencher.iter(|| reference_b6873ddd774db740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8C8D9DBEB42F425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8c8d9dbeb42f425(regime);
                    bencher.iter(|| rust_b8c8d9dbeb42f425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8C8D9DBEB42F425.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8c8d9dbeb42f425(regime);
                    bencher.iter(|| reference_b8c8d9dbeb42f425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9A0B6C8FC7EECCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9a0b6c8fc7eeccc(regime);
                    bencher.iter(|| rust_b9a0b6c8fc7eeccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9A0B6C8FC7EECCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9a0b6c8fc7eeccc(regime);
                    bencher.iter(|| reference_b9a0b6c8fc7eeccc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD61B8F4F89FA21D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd61b8f4f89fa21d(regime);
                    bencher.iter(|| rust_bd61b8f4f89fa21d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD61B8F4F89FA21D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd61b8f4f89fa21d(regime);
                    bencher.iter(|| reference_bd61b8f4f89fa21d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C02251966F35A038.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c02251966f35a038(regime);
                    bencher.iter(|| rust_c02251966f35a038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C02251966F35A038.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c02251966f35a038(regime);
                    bencher.iter(|| reference_c02251966f35a038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C48154B11F7F84F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c48154b11f7f84f4(regime);
                    bencher.iter(|| rust_c48154b11f7f84f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C48154B11F7F84F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c48154b11f7f84f4(regime);
                    bencher.iter(|| reference_c48154b11f7f84f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD4897DA3A91CEA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd4897da3a91cea1(regime);
                    bencher.iter(|| rust_cd4897da3a91cea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD4897DA3A91CEA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd4897da3a91cea1(regime);
                    bencher.iter(|| reference_cd4897da3a91cea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE699B699782C67E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce699b699782c67e(regime);
                    bencher.iter(|| rust_ce699b699782c67e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE699B699782C67E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce699b699782c67e(regime);
                    bencher.iter(|| reference_ce699b699782c67e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D30FA450A667DBEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d30fa450a667dbea(regime);
                    bencher.iter(|| rust_d30fa450a667dbea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D30FA450A667DBEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d30fa450a667dbea(regime);
                    bencher.iter(|| reference_d30fa450a667dbea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D67BD6D4D0D26F61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d67bd6d4d0d26f61(regime);
                    bencher.iter(|| rust_d67bd6d4d0d26f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D67BD6D4D0D26F61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d67bd6d4d0d26f61(regime);
                    bencher.iter(|| reference_d67bd6d4d0d26f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6A79EBE4235E050.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6a79ebe4235e050(regime);
                    bencher.iter(|| rust_d6a79ebe4235e050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6A79EBE4235E050.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6a79ebe4235e050(regime);
                    bencher.iter(|| reference_d6a79ebe4235e050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB768A7D1B583F5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db768a7d1b583f5e(regime);
                    bencher.iter(|| rust_db768a7d1b583f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB768A7D1B583F5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db768a7d1b583f5e(regime);
                    bencher.iter(|| reference_db768a7d1b583f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDF8E2E36B1A62A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddf8e2e36b1a62a9(regime);
                    bencher.iter(|| rust_ddf8e2e36b1a62a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDF8E2E36B1A62A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddf8e2e36b1a62a9(regime);
                    bencher.iter(|| reference_ddf8e2e36b1a62a9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_805991296D96F7F4 , REFERENCE_805991296D96F7F4 , RUST_84953D0BB76BDA69 , REFERENCE_84953D0BB76BDA69 , RUST_85A293F81BDEE9C1 , REFERENCE_85A293F81BDEE9C1 , RUST_85F0A85369F7121E , REFERENCE_85F0A85369F7121E , RUST_896924B0DD29D0B0 , REFERENCE_896924B0DD29D0B0 , RUST_8BDF12DB30C55DE8 , REFERENCE_8BDF12DB30C55DE8 , RUST_9136847B592AF4A6 , REFERENCE_9136847B592AF4A6 , NATIVE_94D4B19BEAA27187 , RUST_94D4B19BEAA27187 , REFERENCE_94D4B19BEAA27187 , RUST_99DC04DF096D93F2 , REFERENCE_99DC04DF096D93F2 , RUST_9A9B39A1A6C96BC0 , REFERENCE_9A9B39A1A6C96BC0 , RUST_9F5B23B68FB31223 , REFERENCE_9F5B23B68FB31223 , RUST_A0A7F906D8152D18 , REFERENCE_A0A7F906D8152D18 , RUST_A6D9C6F7279EF3BC , REFERENCE_A6D9C6F7279EF3BC , RUST_A89CBE601F688CCE , REFERENCE_A89CBE601F688CCE , RUST_A9F9FD52BD790944 , REFERENCE_A9F9FD52BD790944 , RUST_AAE8548E6EEC0310 , REFERENCE_AAE8548E6EEC0310 , RUST_AD53B2AD24F845EB , REFERENCE_AD53B2AD24F845EB , RUST_ADBEA1DECB94EBDF , REFERENCE_ADBEA1DECB94EBDF , RUST_B25F6288D73D8B8A , REFERENCE_B25F6288D73D8B8A , RUST_B6873DDD774DB740 , REFERENCE_B6873DDD774DB740 , RUST_B8C8D9DBEB42F425 , REFERENCE_B8C8D9DBEB42F425 , RUST_B9A0B6C8FC7EECCC , REFERENCE_B9A0B6C8FC7EECCC , RUST_BD61B8F4F89FA21D , REFERENCE_BD61B8F4F89FA21D , RUST_C02251966F35A038 , REFERENCE_C02251966F35A038 , RUST_C48154B11F7F84F4 , REFERENCE_C48154B11F7F84F4 , RUST_CD4897DA3A91CEA1 , REFERENCE_CD4897DA3A91CEA1 , RUST_CE699B699782C67E , REFERENCE_CE699B699782C67E , RUST_D30FA450A667DBEA , REFERENCE_D30FA450A667DBEA , RUST_D67BD6D4D0D26F61 , REFERENCE_D67BD6D4D0D26F61 , RUST_D6A79EBE4235E050 , REFERENCE_D6A79EBE4235E050 , RUST_DB768A7D1B583F5E , REFERENCE_DB768A7D1B583F5E , RUST_DDF8E2E36B1A62A9 , REFERENCE_DDF8E2E36B1A62A9] , } , } ,);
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
