//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_000";
regexity::regex!(Native0, "(?<subdomain>\\b[a-zA-Z]+\\b)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?<subdomain>\\b[a-zA-Z]+\\b)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^[a-zA-Z0-9]+([a-zA-Z_0-9.-]*))$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^[a-zA-Z0-9]+([a-zA-Z_0-9.-]*))$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(^[a-zA-Z0-9]+([a-zA-Z0-9\\_\\.\\-\\+]*))$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(^[a-zA-Z0-9]+([a-zA-Z0-9\\_\\.\\-\\+]*))$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(:[0-9]{2,5})$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(:[0-9]{2,5})$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\.[a-z0-9]*)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\.[a-z0-9]*)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([a-z_A-Z][a-z_0-9A-Z]+) *\\(", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([a-z_A-Z][a-z_0-9A-Z]+) *\\(", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^([a-z][a-z0-9.+-]+:)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^([a-z][a-z0-9.+-]+:)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^([a-z][a-z0-9.+-]+://)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^([a-z][a-z0-9.+-]+://)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^([\\-\\+][0-9\\.,]{8})( dB)?$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^([\\-\\+][0-9\\.,]{8})( dB)?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^([-a-zA-Z][-a-zA-Z0-9]*)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^([-a-zA-Z][-a-zA-Z0-9]*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^([a-zA-Z]+=)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^([a-zA-Z]+=)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^([a-z0-9\\-]+/[a-z0-9\\-\\+\\.]+)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^([a-z0-9\\-]+/[a-z0-9\\-\\+\\.]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^([0-5]?[0-9]):([0-5]?[0-9])$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^([0-5]?[0-9]):([0-5]?[0-9])$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(\\[[0-9]{2}:[0-9]{2}\\])", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(\\[[0-9]{2}:[0-9]{2}\\])", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(SELECT( DISTINCT)?)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(SELECT( DISTINCT)?)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(Podcast ?Addict) ", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(Podcast ?Addict) ", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^([a-zA-Z])[:|](relative)?", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^([a-zA-Z])[:|](relative)?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\A([0-9]+?)0*\\z", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\A([0-9]+?)0*\\z", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^([a-zA-Z\\-]+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^([a-zA-Z\\-]+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^([a-z0-9#]+)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^([a-z0-9#]+)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^([a-z]+)[_-]([a-z0-9]+)$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^([a-z]+)[_-]([a-z0-9]+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^([0-9]+):([0-5]?[0-9]):([0-5]?[0-9])$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^([0-9]+):([0-5]?[0-9]):([0-5]?[0-9])$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^([0-9]+)\\.([0-9.]+)$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^([0-9]+)\\.([0-9.]+)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^([a-z]+)/([a-z]+)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^([a-z]+)/([a-z]+)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\A(?<event_name_slug>[a-z0-9-]+)/(?<event_variation_slug>[a-z0-9-]+)\\z",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\A(?<event_name_slug>[a-z0-9-]+)/(?<event_variation_slug>[a-z0-9-]+)\\z",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^([0-9]+)-([0-9]+),?", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^([0-9]+)-([0-9]+),?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^([0-9]+)-([0-9]+)\\/([0-9]+),?", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^([0-9]+)-([0-9]+)\\/([0-9]+),?", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^([0-9]+):([0-9a-zA-Z/+]*):([0-9a-zA-Z/+]*)$",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^([0-9]+):([0-9a-zA-Z/+]*):([0-9a-zA-Z/+]*)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^([a-z0-9]+)_", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^([a-z0-9]+)_", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^([-+.a-z0-9A-Z]+):", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^([-+.a-z0-9A-Z]+):", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^([0-9]+)\\.sql$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([0-9]+)\\.sql$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\A([a-zA-Z0-9_-]{11})\\z", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\A([a-zA-Z0-9_-]{11})\\z", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1364usize,
        id: "2f9d5528a553939c",
        pattern: "(?<subdomain>\\b[a-zA-Z]+\\b)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackexchange_tag.rb",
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
        index: 2906usize,
        id: "36ce1b1d73fa7a7a",
        pattern: "(^[a-zA-Z0-9]+([a-zA-Z_0-9.-]*))$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Filesystem.php",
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
        index: 2905usize,
        id: "7b867f2b2eac7675",
        pattern: "(^[a-zA-Z0-9]+([a-zA-Z0-9\\_\\.\\-\\+]*))$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/DbHelper.php",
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
        index: 761usize,
        id: "c8b5744a80d9cbab",
        pattern: "(:[0-9]{2,5})$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 2624usize,
        id: "4491435b8fea1462",
        pattern: "(\\.[a-z0-9]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Flex/Storage/AbstractFilesystemStorage.php",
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
        index: 9874usize,
        id: "90b483deeb9a99d1",
        pattern: "^([a-z_A-Z][a-z_0-9A-Z]+) *\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeDocblockParser.php",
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
        index: 9869usize,
        id: "278625e9bbbd3d05",
        pattern: "^([a-z][a-z0-9.+-]+:)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_html2text.php",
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
        index: 9870usize,
        id: "7ddf26623b7a7747",
        pattern: "^([a-z][a-z0-9.+-]+://)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_html2text.php",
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
        index: 9718usize,
        id: "411788ec5fb2bcf6",
        pattern: "^([\\-\\+][0-9\\.,]{8})( dB)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.apetag.php",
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
        index: 9643usize,
        id: "d957c7893c00ef92",
        pattern: "^([-a-zA-Z][-a-zA-Z0-9]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 9851usize,
        id: "2f39d9de8d7a8a46",
        pattern: "^([a-zA-Z]+=)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/_ldap.pm",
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
        index: 9825usize,
        id: "7aba6d7b0eedabc0",
        pattern: "^([a-z0-9\\-]+/[a-z0-9\\-\\+\\.]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/FileBinaryMimeTypeGuesser.php",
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
        index: 9647usize,
        id: "aa4499d72bf08d67",
        pattern: "^([0-5]?[0-9]):([0-5]?[0-9])$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 9934usize,
        id: "7fe7ac93fe1592f2",
        pattern: "^(\\[[0-9]{2}:[0-9]{2}\\])",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.lyrics3.php",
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
        index: 9596usize,
        id: "64fdfc8f6c0db3aa",
        pattern: "^(SELECT( DISTINCT)?)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/pdo/subdrivers/pdo_sqlsrv_driver.php",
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
        index: 9584usize,
        id: "23e8d1d8d2b5bf34",
        pattern: "^(Podcast ?Addict) ",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9850usize,
        id: "2d09624330f0fa94",
        pattern: "^([a-zA-Z])[:|](relative)?",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/file/Win32.pm",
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
        index: 7028usize,
        id: "171b2fafaea4afd7",
        pattern: "\\A([0-9]+?)0*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/time/timespan.rb",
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
        index: 9848usize,
        id: "abf93eec9edf5886",
        pattern: "^([a-zA-Z\\-]+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
        index: 9824usize,
        id: "522d66ae61633226",
        pattern: "^([a-z0-9#]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/index.php",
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
        index: 9863usize,
        id: "f4a3d2bdd81d5725",
        pattern: "^([a-z]+)[_-]([a-z0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube.php",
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
        index: 9662usize,
        id: "dcc5c3b2f6d6107f",
        pattern: "^([0-9]+):([0-5]?[0-9]):([0-5]?[0-9])$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 9664usize,
        id: "a8d921f2316b1feb",
        pattern: "^([0-9]+)\\.([0-9.]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
        index: 9862usize,
        id: "d97fa4ed3b3870d2",
        pattern: "^([a-z]+)/([a-z]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/iniset.php",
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
        index: 7010usize,
        id: "e84f1bcdd7097b21",
        pattern: "\\A(?<event_name_slug>[a-z0-9-]+)/(?<event_variation_slug>[a-z0-9-]+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/event_tag.rb",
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
        index: 9660usize,
        id: "512aa08036227749",
        pattern: "^([0-9]+)-([0-9]+),?",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Scheduler/Cron.php",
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
        index: 9661usize,
        id: "79ebefd25cc15cd8",
        pattern: "^([0-9]+)-([0-9]+)\\/([0-9]+),?",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Scheduler/Cron.php",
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
        index: 9663usize,
        id: "f66e358faaa1758d",
        pattern: "^([0-9]+):([0-9a-zA-Z/+]*):([0-9a-zA-Z/+]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 9827usize,
        id: "6fb7997a880da202",
        pattern: "^([a-z0-9]+)_",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Mysql.pm",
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
        index: 9632usize,
        id: "b2a64d60cabf8c33",
        pattern: "^([-+.a-z0-9A-Z]+):",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 9665usize,
        id: "2f86a5721322285b",
        pattern: "^([0-9]+)\\.sql$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_utils.php",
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
        index: 7038usize,
        id: "5f620b2124fb5bc5",
        pattern: "\\A([a-zA-Z0-9_-]{11})\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/youtube_tag.rb",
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
    fn setup_rust_2f9d5528a553939c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F9D5528A553939C,
        GROUP_NAME,
        "count_rust_subdomain_b_a_za_2f9d5528a553939c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f9d5528a553939c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f9d5528a553939c)]
    fn rust_2f9d5528a553939c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f9d5528a553939c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f9d5528a553939c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F9D5528A553939C,
        GROUP_NAME,
        "count_rust_subdomain_b_a_za_2f9d5528a553939c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f9d5528a553939c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f9d5528a553939c)]
    fn reference_2f9d5528a553939c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f9d5528a553939c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36ce1b1d73fa7a7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36CE1B1D73FA7A7A,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_36ce1b1d73fa7a7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36ce1b1d73fa7a7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36ce1b1d73fa7a7a)]
    fn native_36ce1b1d73fa7a7a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36ce1b1d73fa7a7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36ce1b1d73fa7a7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36CE1B1D73FA7A7A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_36ce1b1d73fa7a7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36ce1b1d73fa7a7a)]
    fn rust_36ce1b1d73fa7a7a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36ce1b1d73fa7a7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36ce1b1d73fa7a7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36CE1B1D73FA7A7A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_36ce1b1d73fa7a7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36ce1b1d73fa7a7a)]
    fn reference_36ce1b1d73fa7a7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36ce1b1d73fa7a7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b867f2b2eac7675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B867F2B2EAC7675,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_7b867f2b2eac7675"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b867f2b2eac7675)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b867f2b2eac7675)]
    fn native_7b867f2b2eac7675(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b867f2b2eac7675"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b867f2b2eac7675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B867F2B2EAC7675,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7b867f2b2eac7675"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b867f2b2eac7675)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b867f2b2eac7675)]
    fn rust_7b867f2b2eac7675(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b867f2b2eac7675"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b867f2b2eac7675(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B867F2B2EAC7675,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7b867f2b2eac7675"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b867f2b2eac7675)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b867f2b2eac7675)]
    fn reference_7b867f2b2eac7675(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b867f2b2eac7675"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8b5744a80d9cbab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8B5744A80D9CBAB,
        GROUP_NAME,
        "count_pcre_0_9_2_5_c8b5744a80d9cbab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8b5744a80d9cbab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8b5744a80d9cbab)]
    fn native_c8b5744a80d9cbab(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8b5744a80d9cbab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8b5744a80d9cbab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8B5744A80D9CBAB,
        GROUP_NAME,
        "count_rust_0_9_2_5_c8b5744a80d9cbab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8b5744a80d9cbab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8b5744a80d9cbab)]
    fn rust_c8b5744a80d9cbab(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8b5744a80d9cbab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8b5744a80d9cbab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8B5744A80D9CBAB,
        GROUP_NAME,
        "count_rust_0_9_2_5_c8b5744a80d9cbab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8b5744a80d9cbab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8b5744a80d9cbab)]
    fn reference_c8b5744a80d9cbab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8b5744a80d9cbab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4491435b8fea1462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4491435B8FEA1462,
        GROUP_NAME,
        "count_pcre_a_z0_9_4491435b8fea1462"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4491435b8fea1462)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4491435b8fea1462)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4491435b8fea1462)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4491435b8fea1462)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4491435b8fea1462)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4491435b8fea1462)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4491435b8fea1462)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4491435b8fea1462)]
    #[bench::space_run(args = (8usize), setup = setup_native_4491435b8fea1462)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4491435b8fea1462)]
    #[bench::alternating(args = (10usize), setup = setup_native_4491435b8fea1462)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4491435b8fea1462)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4491435b8fea1462)]
    fn native_4491435b8fea1462(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4491435b8fea1462"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4491435b8fea1462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4491435B8FEA1462,
        GROUP_NAME,
        "count_rust_a_z0_9_4491435b8fea1462"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4491435b8fea1462)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4491435b8fea1462)]
    fn rust_4491435b8fea1462(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4491435b8fea1462"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4491435b8fea1462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4491435B8FEA1462,
        GROUP_NAME,
        "count_rust_a_z0_9_4491435b8fea1462"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4491435b8fea1462)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4491435b8fea1462)]
    fn reference_4491435b8fea1462(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4491435b8fea1462"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90b483deeb9a99d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90B483DEEB9A99D1,
        GROUP_NAME,
        "count_rust_a_z_a_z_90b483deeb9a99d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90b483deeb9a99d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90b483deeb9a99d1)]
    fn rust_90b483deeb9a99d1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90b483deeb9a99d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90b483deeb9a99d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90B483DEEB9A99D1,
        GROUP_NAME,
        "count_rust_a_z_a_z_90b483deeb9a99d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90b483deeb9a99d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90b483deeb9a99d1)]
    fn reference_90b483deeb9a99d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90b483deeb9a99d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_278625e9bbbd3d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_278625E9BBBD3D05,
        GROUP_NAME,
        "count_rust_a_z_a_z0_278625e9bbbd3d05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_278625e9bbbd3d05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_278625e9bbbd3d05)]
    fn rust_278625e9bbbd3d05(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_278625e9bbbd3d05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_278625e9bbbd3d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_278625E9BBBD3D05,
        GROUP_NAME,
        "count_rust_a_z_a_z0_278625e9bbbd3d05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_278625e9bbbd3d05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_278625e9bbbd3d05)]
    fn reference_278625e9bbbd3d05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_278625e9bbbd3d05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ddf26623b7a7747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DDF26623B7A7747,
        GROUP_NAME,
        "count_rust_a_z_a_z0_7ddf26623b7a7747"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ddf26623b7a7747)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ddf26623b7a7747)]
    fn rust_7ddf26623b7a7747(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ddf26623b7a7747"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ddf26623b7a7747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DDF26623B7A7747,
        GROUP_NAME,
        "count_rust_a_z_a_z0_7ddf26623b7a7747"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ddf26623b7a7747)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ddf26623b7a7747)]
    fn reference_7ddf26623b7a7747(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ddf26623b7a7747"
        );
        std::hint::black_box(result)
    }
    fn setup_native_411788ec5fb2bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_411788EC5FB2BCF6,
        GROUP_NAME,
        "count_pcre_0_9_8_db_411788ec5fb2bcf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_411788ec5fb2bcf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_411788ec5fb2bcf6)]
    fn native_411788ec5fb2bcf6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_411788ec5fb2bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_411788ec5fb2bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_411788EC5FB2BCF6,
        GROUP_NAME,
        "count_rust_0_9_8_db_411788ec5fb2bcf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_411788ec5fb2bcf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_411788ec5fb2bcf6)]
    fn rust_411788ec5fb2bcf6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_411788ec5fb2bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_411788ec5fb2bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_411788EC5FB2BCF6,
        GROUP_NAME,
        "count_rust_0_9_8_db_411788ec5fb2bcf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_411788ec5fb2bcf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_411788ec5fb2bcf6)]
    fn reference_411788ec5fb2bcf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_411788ec5fb2bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d957c7893c00ef92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D957C7893C00EF92,
        GROUP_NAME,
        "count_pcre_a_za_z_a_d957c7893c00ef92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::space_run(args = (8usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::alternating(args = (10usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d957c7893c00ef92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d957c7893c00ef92)]
    fn native_d957c7893c00ef92(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d957c7893c00ef92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d957c7893c00ef92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D957C7893C00EF92,
        GROUP_NAME,
        "count_rust_a_za_z_a_d957c7893c00ef92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d957c7893c00ef92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d957c7893c00ef92)]
    fn rust_d957c7893c00ef92(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d957c7893c00ef92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d957c7893c00ef92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D957C7893C00EF92,
        GROUP_NAME,
        "count_rust_a_za_z_a_d957c7893c00ef92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d957c7893c00ef92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d957c7893c00ef92)]
    fn reference_d957c7893c00ef92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d957c7893c00ef92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f39d9de8d7a8a46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F39D9DE8D7A8A46,
        GROUP_NAME,
        "count_rust_a_za_z_2f39d9de8d7a8a46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f39d9de8d7a8a46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f39d9de8d7a8a46)]
    fn rust_2f39d9de8d7a8a46(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f39d9de8d7a8a46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f39d9de8d7a8a46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F39D9DE8D7A8A46,
        GROUP_NAME,
        "count_rust_a_za_z_2f39d9de8d7a8a46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f39d9de8d7a8a46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f39d9de8d7a8a46)]
    fn reference_2f39d9de8d7a8a46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f39d9de8d7a8a46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7aba6d7b0eedabc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7ABA6D7B0EEDABC0,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_7aba6d7b0eedabc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7aba6d7b0eedabc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7aba6d7b0eedabc0)]
    fn native_7aba6d7b0eedabc0(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7aba6d7b0eedabc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aba6d7b0eedabc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7ABA6D7B0EEDABC0,
        GROUP_NAME,
        "count_rust_a_z0_9_a_7aba6d7b0eedabc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aba6d7b0eedabc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aba6d7b0eedabc0)]
    fn rust_7aba6d7b0eedabc0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aba6d7b0eedabc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aba6d7b0eedabc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7ABA6D7B0EEDABC0,
        GROUP_NAME,
        "count_rust_a_z0_9_a_7aba6d7b0eedabc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aba6d7b0eedabc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aba6d7b0eedabc0)]
    fn reference_7aba6d7b0eedabc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aba6d7b0eedabc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa4499d72bf08d67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA4499D72BF08D67,
        GROUP_NAME,
        "count_pcre_0_5_0_9_aa4499d72bf08d67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa4499d72bf08d67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa4499d72bf08d67)]
    fn native_aa4499d72bf08d67(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa4499d72bf08d67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa4499d72bf08d67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA4499D72BF08D67,
        GROUP_NAME,
        "count_rust_0_5_0_9_aa4499d72bf08d67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa4499d72bf08d67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa4499d72bf08d67)]
    fn rust_aa4499d72bf08d67(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa4499d72bf08d67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa4499d72bf08d67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA4499D72BF08D67,
        GROUP_NAME,
        "count_rust_0_5_0_9_aa4499d72bf08d67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa4499d72bf08d67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa4499d72bf08d67)]
    fn reference_aa4499d72bf08d67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa4499d72bf08d67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fe7ac93fe1592f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FE7AC93FE1592F2,
        GROUP_NAME,
        "count_rust_0_9_2_0_7fe7ac93fe1592f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fe7ac93fe1592f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fe7ac93fe1592f2)]
    fn rust_7fe7ac93fe1592f2(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fe7ac93fe1592f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fe7ac93fe1592f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FE7AC93FE1592F2,
        GROUP_NAME,
        "count_rust_0_9_2_0_7fe7ac93fe1592f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fe7ac93fe1592f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fe7ac93fe1592f2)]
    fn reference_7fe7ac93fe1592f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fe7ac93fe1592f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64fdfc8f6c0db3aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64FDFC8F6C0DB3AA,
        GROUP_NAME,
        "count_pcre_select_distinct_64fdfc8f6c0db3aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64fdfc8f6c0db3aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64fdfc8f6c0db3aa)]
    fn native_64fdfc8f6c0db3aa(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64fdfc8f6c0db3aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64fdfc8f6c0db3aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64FDFC8F6C0DB3AA,
        GROUP_NAME,
        "count_rust_select_distinct_64fdfc8f6c0db3aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64fdfc8f6c0db3aa)]
    fn rust_64fdfc8f6c0db3aa(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64fdfc8f6c0db3aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64fdfc8f6c0db3aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64FDFC8F6C0DB3AA,
        GROUP_NAME,
        "count_rust_select_distinct_64fdfc8f6c0db3aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64fdfc8f6c0db3aa)]
    fn reference_64fdfc8f6c0db3aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64fdfc8f6c0db3aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23e8d1d8d2b5bf34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23E8D1D8D2B5BF34,
        GROUP_NAME,
        "count_rust_podcast_addict_23e8d1d8d2b5bf34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23e8d1d8d2b5bf34)]
    fn rust_23e8d1d8d2b5bf34(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23e8d1d8d2b5bf34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23e8d1d8d2b5bf34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23E8D1D8D2B5BF34,
        GROUP_NAME,
        "count_rust_podcast_addict_23e8d1d8d2b5bf34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23e8d1d8d2b5bf34)]
    fn reference_23e8d1d8d2b5bf34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23e8d1d8d2b5bf34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d09624330f0fa94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D09624330F0FA94,
        GROUP_NAME,
        "count_rust_a_za_z_relative_2d09624330f0fa94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d09624330f0fa94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d09624330f0fa94)]
    fn rust_2d09624330f0fa94(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d09624330f0fa94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d09624330f0fa94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D09624330F0FA94,
        GROUP_NAME,
        "count_rust_a_za_z_relative_2d09624330f0fa94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d09624330f0fa94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d09624330f0fa94)]
    fn reference_2d09624330f0fa94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d09624330f0fa94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_171b2fafaea4afd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_171B2FAFAEA4AFD7,
        GROUP_NAME,
        "count_pcre_a_0_9_0_171b2fafaea4afd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_171b2fafaea4afd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_171b2fafaea4afd7)]
    fn native_171b2fafaea4afd7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_171b2fafaea4afd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_171b2fafaea4afd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_171B2FAFAEA4AFD7,
        GROUP_NAME,
        "count_rust_a_0_9_0_171b2fafaea4afd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_171b2fafaea4afd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_171b2fafaea4afd7)]
    fn rust_171b2fafaea4afd7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_171b2fafaea4afd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_171b2fafaea4afd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_171B2FAFAEA4AFD7,
        GROUP_NAME,
        "count_rust_a_0_9_0_171b2fafaea4afd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_171b2fafaea4afd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_171b2fafaea4afd7)]
    fn reference_171b2fafaea4afd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_171b2fafaea4afd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abf93eec9edf5886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABF93EEC9EDF5886,
        GROUP_NAME,
        "count_pcre_a_za_z_abf93eec9edf5886"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::space_run(args = (8usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::alternating(args = (10usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abf93eec9edf5886)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abf93eec9edf5886)]
    fn native_abf93eec9edf5886(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abf93eec9edf5886"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abf93eec9edf5886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABF93EEC9EDF5886,
        GROUP_NAME,
        "count_rust_a_za_z_abf93eec9edf5886"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abf93eec9edf5886)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abf93eec9edf5886)]
    fn rust_abf93eec9edf5886(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abf93eec9edf5886"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abf93eec9edf5886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABF93EEC9EDF5886,
        GROUP_NAME,
        "count_rust_a_za_z_abf93eec9edf5886"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abf93eec9edf5886)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abf93eec9edf5886)]
    fn reference_abf93eec9edf5886(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abf93eec9edf5886"
        );
        std::hint::black_box(result)
    }
    fn setup_native_522d66ae61633226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_522D66AE61633226,
        GROUP_NAME,
        "count_pcre_a_z0_9_522d66ae61633226"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_522d66ae61633226)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_522d66ae61633226)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_522d66ae61633226)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_522d66ae61633226)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_522d66ae61633226)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_522d66ae61633226)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_522d66ae61633226)]
    #[bench::zero_run(args = (7usize), setup = setup_native_522d66ae61633226)]
    #[bench::space_run(args = (8usize), setup = setup_native_522d66ae61633226)]
    #[bench::newline_run(args = (9usize), setup = setup_native_522d66ae61633226)]
    #[bench::alternating(args = (10usize), setup = setup_native_522d66ae61633226)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_522d66ae61633226)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_522d66ae61633226)]
    fn native_522d66ae61633226(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_522d66ae61633226"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_522d66ae61633226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_522D66AE61633226,
        GROUP_NAME,
        "count_rust_a_z0_9_522d66ae61633226"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_522d66ae61633226)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_522d66ae61633226)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_522d66ae61633226)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_522d66ae61633226)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_522d66ae61633226)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_522d66ae61633226)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_522d66ae61633226)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_522d66ae61633226)]
    #[bench::space_run(args = (8usize), setup = setup_rust_522d66ae61633226)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_522d66ae61633226)]
    #[bench::alternating(args = (10usize), setup = setup_rust_522d66ae61633226)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_522d66ae61633226)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_522d66ae61633226)]
    fn rust_522d66ae61633226(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_522d66ae61633226"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_522d66ae61633226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_522D66AE61633226,
        GROUP_NAME,
        "count_rust_a_z0_9_522d66ae61633226"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_522d66ae61633226)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_522d66ae61633226)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_522d66ae61633226)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_522d66ae61633226)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_522d66ae61633226)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_522d66ae61633226)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_522d66ae61633226)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_522d66ae61633226)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_522d66ae61633226)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_522d66ae61633226)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_522d66ae61633226)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_522d66ae61633226)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_522d66ae61633226)]
    fn reference_522d66ae61633226(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_522d66ae61633226"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4a3d2bdd81d5725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4A3D2BDD81D5725,
        GROUP_NAME,
        "count_pcre_a_z_a_z0_f4a3d2bdd81d5725"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4a3d2bdd81d5725)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4a3d2bdd81d5725)]
    fn native_f4a3d2bdd81d5725(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4a3d2bdd81d5725"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4a3d2bdd81d5725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4A3D2BDD81D5725,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f4a3d2bdd81d5725"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4a3d2bdd81d5725)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4a3d2bdd81d5725)]
    fn rust_f4a3d2bdd81d5725(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4a3d2bdd81d5725"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4a3d2bdd81d5725(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4A3D2BDD81D5725,
        GROUP_NAME,
        "count_rust_a_z_a_z0_f4a3d2bdd81d5725"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4a3d2bdd81d5725)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4a3d2bdd81d5725)]
    fn reference_f4a3d2bdd81d5725(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4a3d2bdd81d5725"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcc5c3b2f6d6107f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCC5C3B2F6D6107F,
        GROUP_NAME,
        "count_pcre_0_9_0_5_dcc5c3b2f6d6107f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcc5c3b2f6d6107f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcc5c3b2f6d6107f)]
    fn native_dcc5c3b2f6d6107f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcc5c3b2f6d6107f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcc5c3b2f6d6107f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCC5C3B2F6D6107F,
        GROUP_NAME,
        "count_rust_0_9_0_5_dcc5c3b2f6d6107f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcc5c3b2f6d6107f)]
    fn rust_dcc5c3b2f6d6107f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcc5c3b2f6d6107f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcc5c3b2f6d6107f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCC5C3B2F6D6107F,
        GROUP_NAME,
        "count_rust_0_9_0_5_dcc5c3b2f6d6107f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcc5c3b2f6d6107f)]
    fn reference_dcc5c3b2f6d6107f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcc5c3b2f6d6107f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8d921f2316b1feb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8D921F2316B1FEB,
        GROUP_NAME,
        "count_pcre_0_9_0_9_a8d921f2316b1feb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8d921f2316b1feb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8d921f2316b1feb)]
    fn native_a8d921f2316b1feb(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8d921f2316b1feb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8d921f2316b1feb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8D921F2316B1FEB,
        GROUP_NAME,
        "count_rust_0_9_0_9_a8d921f2316b1feb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8d921f2316b1feb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8d921f2316b1feb)]
    fn rust_a8d921f2316b1feb(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8d921f2316b1feb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8d921f2316b1feb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8D921F2316B1FEB,
        GROUP_NAME,
        "count_rust_0_9_0_9_a8d921f2316b1feb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8d921f2316b1feb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8d921f2316b1feb)]
    fn reference_a8d921f2316b1feb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8d921f2316b1feb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d97fa4ed3b3870d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D97FA4ED3B3870D2,
        GROUP_NAME,
        "count_pcre_a_z_a_z_d97fa4ed3b3870d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d97fa4ed3b3870d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d97fa4ed3b3870d2)]
    fn native_d97fa4ed3b3870d2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d97fa4ed3b3870d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d97fa4ed3b3870d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D97FA4ED3B3870D2,
        GROUP_NAME,
        "count_rust_a_z_a_z_d97fa4ed3b3870d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d97fa4ed3b3870d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d97fa4ed3b3870d2)]
    fn rust_d97fa4ed3b3870d2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d97fa4ed3b3870d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d97fa4ed3b3870d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D97FA4ED3B3870D2,
        GROUP_NAME,
        "count_rust_a_z_a_z_d97fa4ed3b3870d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d97fa4ed3b3870d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d97fa4ed3b3870d2)]
    fn reference_d97fa4ed3b3870d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d97fa4ed3b3870d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e84f1bcdd7097b21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E84F1BCDD7097B21,
        GROUP_NAME,
        "count_rust_a_event_name_slug_e84f1bcdd7097b21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e84f1bcdd7097b21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e84f1bcdd7097b21)]
    fn rust_e84f1bcdd7097b21(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e84f1bcdd7097b21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e84f1bcdd7097b21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E84F1BCDD7097B21,
        GROUP_NAME,
        "count_rust_a_event_name_slug_e84f1bcdd7097b21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e84f1bcdd7097b21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e84f1bcdd7097b21)]
    fn reference_e84f1bcdd7097b21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e84f1bcdd7097b21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_512aa08036227749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_512AA08036227749,
        GROUP_NAME,
        "count_pcre_0_9_0_9_512aa08036227749"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_512aa08036227749)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_512aa08036227749)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_512aa08036227749)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_512aa08036227749)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_512aa08036227749)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_512aa08036227749)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_512aa08036227749)]
    #[bench::zero_run(args = (7usize), setup = setup_native_512aa08036227749)]
    #[bench::space_run(args = (8usize), setup = setup_native_512aa08036227749)]
    #[bench::newline_run(args = (9usize), setup = setup_native_512aa08036227749)]
    #[bench::alternating(args = (10usize), setup = setup_native_512aa08036227749)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_512aa08036227749)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_512aa08036227749)]
    fn native_512aa08036227749(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_512aa08036227749"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_512aa08036227749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_512AA08036227749,
        GROUP_NAME,
        "count_rust_0_9_0_9_512aa08036227749"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_512aa08036227749)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_512aa08036227749)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_512aa08036227749)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_512aa08036227749)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_512aa08036227749)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_512aa08036227749)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_512aa08036227749)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_512aa08036227749)]
    #[bench::space_run(args = (8usize), setup = setup_rust_512aa08036227749)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_512aa08036227749)]
    #[bench::alternating(args = (10usize), setup = setup_rust_512aa08036227749)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_512aa08036227749)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_512aa08036227749)]
    fn rust_512aa08036227749(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_512aa08036227749"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_512aa08036227749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_512AA08036227749,
        GROUP_NAME,
        "count_rust_0_9_0_9_512aa08036227749"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_512aa08036227749)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_512aa08036227749)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_512aa08036227749)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_512aa08036227749)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_512aa08036227749)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_512aa08036227749)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_512aa08036227749)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_512aa08036227749)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_512aa08036227749)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_512aa08036227749)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_512aa08036227749)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_512aa08036227749)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_512aa08036227749)]
    fn reference_512aa08036227749(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_512aa08036227749"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79ebefd25cc15cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79EBEFD25CC15CD8,
        GROUP_NAME,
        "count_pcre_0_9_0_9_79ebefd25cc15cd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79ebefd25cc15cd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79ebefd25cc15cd8)]
    fn native_79ebefd25cc15cd8(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79ebefd25cc15cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79ebefd25cc15cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79EBEFD25CC15CD8,
        GROUP_NAME,
        "count_rust_0_9_0_9_79ebefd25cc15cd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79ebefd25cc15cd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79ebefd25cc15cd8)]
    fn rust_79ebefd25cc15cd8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79ebefd25cc15cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79ebefd25cc15cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79EBEFD25CC15CD8,
        GROUP_NAME,
        "count_rust_0_9_0_9_79ebefd25cc15cd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79ebefd25cc15cd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79ebefd25cc15cd8)]
    fn reference_79ebefd25cc15cd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79ebefd25cc15cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f66e358faaa1758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F66E358FAAA1758D,
        GROUP_NAME,
        "count_pcre_0_9_0_9a_f66e358faaa1758d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f66e358faaa1758d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f66e358faaa1758d)]
    fn native_f66e358faaa1758d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f66e358faaa1758d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f66e358faaa1758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F66E358FAAA1758D,
        GROUP_NAME,
        "count_rust_0_9_0_9a_f66e358faaa1758d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f66e358faaa1758d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f66e358faaa1758d)]
    fn rust_f66e358faaa1758d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f66e358faaa1758d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f66e358faaa1758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F66E358FAAA1758D,
        GROUP_NAME,
        "count_rust_0_9_0_9a_f66e358faaa1758d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f66e358faaa1758d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f66e358faaa1758d)]
    fn reference_f66e358faaa1758d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f66e358faaa1758d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fb7997a880da202(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FB7997A880DA202,
        GROUP_NAME,
        "count_rust_a_z0_9_6fb7997a880da202"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fb7997a880da202)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fb7997a880da202)]
    fn rust_6fb7997a880da202(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fb7997a880da202"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fb7997a880da202(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FB7997A880DA202,
        GROUP_NAME,
        "count_rust_a_z0_9_6fb7997a880da202"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fb7997a880da202)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fb7997a880da202)]
    fn reference_6fb7997a880da202(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fb7997a880da202"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2a64d60cabf8c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2A64D60CABF8C33,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_b2a64d60cabf8c33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2a64d60cabf8c33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2a64d60cabf8c33)]
    fn rust_b2a64d60cabf8c33(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2a64d60cabf8c33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2a64d60cabf8c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2A64D60CABF8C33,
        GROUP_NAME,
        "count_rust_a_z0_9a_z_b2a64d60cabf8c33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2a64d60cabf8c33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2a64d60cabf8c33)]
    fn reference_b2a64d60cabf8c33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2a64d60cabf8c33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f86a5721322285b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F86A5721322285B,
        GROUP_NAME,
        "count_pcre_0_9_sql_2f86a5721322285b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f86a5721322285b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f86a5721322285b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f86a5721322285b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f86a5721322285b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f86a5721322285b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f86a5721322285b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f86a5721322285b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f86a5721322285b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f86a5721322285b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f86a5721322285b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f86a5721322285b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f86a5721322285b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f86a5721322285b)]
    fn native_2f86a5721322285b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f86a5721322285b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f86a5721322285b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F86A5721322285B,
        GROUP_NAME,
        "count_rust_0_9_sql_2f86a5721322285b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f86a5721322285b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f86a5721322285b)]
    fn rust_2f86a5721322285b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f86a5721322285b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f86a5721322285b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F86A5721322285B,
        GROUP_NAME,
        "count_rust_0_9_sql_2f86a5721322285b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f86a5721322285b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f86a5721322285b)]
    fn reference_2f86a5721322285b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f86a5721322285b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f620b2124fb5bc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F620B2124FB5BC5,
        GROUP_NAME,
        "count_rust_a_a_za_z0_5f620b2124fb5bc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f620b2124fb5bc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f620b2124fb5bc5)]
    fn rust_5f620b2124fb5bc5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f620b2124fb5bc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f620b2124fb5bc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F620B2124FB5BC5,
        GROUP_NAME,
        "count_rust_a_a_za_z0_5f620b2124fb5bc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f620b2124fb5bc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f620b2124fb5bc5)]
    fn reference_5f620b2124fb5bc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f620b2124fb5bc5"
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
                criterion::BenchmarkId::new(RUST_2F9D5528A553939C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f9d5528a553939c(regime);
                    bencher.iter(|| rust_2f9d5528a553939c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F9D5528A553939C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f9d5528a553939c(regime);
                    bencher.iter(|| reference_2f9d5528a553939c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36CE1B1D73FA7A7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36ce1b1d73fa7a7a(regime);
                    bencher.iter(|| native_36ce1b1d73fa7a7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36CE1B1D73FA7A7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36ce1b1d73fa7a7a(regime);
                    bencher.iter(|| rust_36ce1b1d73fa7a7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36CE1B1D73FA7A7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36ce1b1d73fa7a7a(regime);
                    bencher.iter(|| reference_36ce1b1d73fa7a7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B867F2B2EAC7675.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b867f2b2eac7675(regime);
                    bencher.iter(|| native_7b867f2b2eac7675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B867F2B2EAC7675.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b867f2b2eac7675(regime);
                    bencher.iter(|| rust_7b867f2b2eac7675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B867F2B2EAC7675.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b867f2b2eac7675(regime);
                    bencher.iter(|| reference_7b867f2b2eac7675(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8B5744A80D9CBAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8b5744a80d9cbab(regime);
                    bencher.iter(|| native_c8b5744a80d9cbab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8B5744A80D9CBAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8b5744a80d9cbab(regime);
                    bencher.iter(|| rust_c8b5744a80d9cbab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8B5744A80D9CBAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8b5744a80d9cbab(regime);
                    bencher.iter(|| reference_c8b5744a80d9cbab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4491435B8FEA1462.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4491435b8fea1462(regime);
                    bencher.iter(|| native_4491435b8fea1462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4491435B8FEA1462.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4491435b8fea1462(regime);
                    bencher.iter(|| rust_4491435b8fea1462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4491435B8FEA1462.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4491435b8fea1462(regime);
                    bencher.iter(|| reference_4491435b8fea1462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90B483DEEB9A99D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90b483deeb9a99d1(regime);
                    bencher.iter(|| rust_90b483deeb9a99d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90B483DEEB9A99D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90b483deeb9a99d1(regime);
                    bencher.iter(|| reference_90b483deeb9a99d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_278625E9BBBD3D05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_278625e9bbbd3d05(regime);
                    bencher.iter(|| rust_278625e9bbbd3d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_278625E9BBBD3D05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_278625e9bbbd3d05(regime);
                    bencher.iter(|| reference_278625e9bbbd3d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DDF26623B7A7747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ddf26623b7a7747(regime);
                    bencher.iter(|| rust_7ddf26623b7a7747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DDF26623B7A7747.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ddf26623b7a7747(regime);
                    bencher.iter(|| reference_7ddf26623b7a7747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_411788EC5FB2BCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_411788ec5fb2bcf6(regime);
                    bencher.iter(|| native_411788ec5fb2bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_411788EC5FB2BCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_411788ec5fb2bcf6(regime);
                    bencher.iter(|| rust_411788ec5fb2bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_411788EC5FB2BCF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_411788ec5fb2bcf6(regime);
                    bencher.iter(|| reference_411788ec5fb2bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D957C7893C00EF92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d957c7893c00ef92(regime);
                    bencher.iter(|| native_d957c7893c00ef92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D957C7893C00EF92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d957c7893c00ef92(regime);
                    bencher.iter(|| rust_d957c7893c00ef92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D957C7893C00EF92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d957c7893c00ef92(regime);
                    bencher.iter(|| reference_d957c7893c00ef92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F39D9DE8D7A8A46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f39d9de8d7a8a46(regime);
                    bencher.iter(|| rust_2f39d9de8d7a8a46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F39D9DE8D7A8A46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f39d9de8d7a8a46(regime);
                    bencher.iter(|| reference_2f39d9de8d7a8a46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7ABA6D7B0EEDABC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7aba6d7b0eedabc0(regime);
                    bencher.iter(|| native_7aba6d7b0eedabc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7ABA6D7B0EEDABC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aba6d7b0eedabc0(regime);
                    bencher.iter(|| rust_7aba6d7b0eedabc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7ABA6D7B0EEDABC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aba6d7b0eedabc0(regime);
                    bencher.iter(|| reference_7aba6d7b0eedabc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA4499D72BF08D67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa4499d72bf08d67(regime);
                    bencher.iter(|| native_aa4499d72bf08d67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA4499D72BF08D67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa4499d72bf08d67(regime);
                    bencher.iter(|| rust_aa4499d72bf08d67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA4499D72BF08D67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa4499d72bf08d67(regime);
                    bencher.iter(|| reference_aa4499d72bf08d67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FE7AC93FE1592F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fe7ac93fe1592f2(regime);
                    bencher.iter(|| rust_7fe7ac93fe1592f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FE7AC93FE1592F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fe7ac93fe1592f2(regime);
                    bencher.iter(|| reference_7fe7ac93fe1592f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64FDFC8F6C0DB3AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64fdfc8f6c0db3aa(regime);
                    bencher.iter(|| native_64fdfc8f6c0db3aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64FDFC8F6C0DB3AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64fdfc8f6c0db3aa(regime);
                    bencher.iter(|| rust_64fdfc8f6c0db3aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64FDFC8F6C0DB3AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64fdfc8f6c0db3aa(regime);
                    bencher.iter(|| reference_64fdfc8f6c0db3aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23E8D1D8D2B5BF34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23e8d1d8d2b5bf34(regime);
                    bencher.iter(|| rust_23e8d1d8d2b5bf34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23E8D1D8D2B5BF34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23e8d1d8d2b5bf34(regime);
                    bencher.iter(|| reference_23e8d1d8d2b5bf34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D09624330F0FA94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d09624330f0fa94(regime);
                    bencher.iter(|| rust_2d09624330f0fa94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D09624330F0FA94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d09624330f0fa94(regime);
                    bencher.iter(|| reference_2d09624330f0fa94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_171B2FAFAEA4AFD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_171b2fafaea4afd7(regime);
                    bencher.iter(|| native_171b2fafaea4afd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_171B2FAFAEA4AFD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_171b2fafaea4afd7(regime);
                    bencher.iter(|| rust_171b2fafaea4afd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_171B2FAFAEA4AFD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_171b2fafaea4afd7(regime);
                    bencher.iter(|| reference_171b2fafaea4afd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABF93EEC9EDF5886.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abf93eec9edf5886(regime);
                    bencher.iter(|| native_abf93eec9edf5886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABF93EEC9EDF5886.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abf93eec9edf5886(regime);
                    bencher.iter(|| rust_abf93eec9edf5886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABF93EEC9EDF5886.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abf93eec9edf5886(regime);
                    bencher.iter(|| reference_abf93eec9edf5886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_522D66AE61633226.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_522d66ae61633226(regime);
                    bencher.iter(|| native_522d66ae61633226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_522D66AE61633226.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_522d66ae61633226(regime);
                    bencher.iter(|| rust_522d66ae61633226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_522D66AE61633226.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_522d66ae61633226(regime);
                    bencher.iter(|| reference_522d66ae61633226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4A3D2BDD81D5725.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4a3d2bdd81d5725(regime);
                    bencher.iter(|| native_f4a3d2bdd81d5725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4A3D2BDD81D5725.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4a3d2bdd81d5725(regime);
                    bencher.iter(|| rust_f4a3d2bdd81d5725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4A3D2BDD81D5725.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4a3d2bdd81d5725(regime);
                    bencher.iter(|| reference_f4a3d2bdd81d5725(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCC5C3B2F6D6107F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcc5c3b2f6d6107f(regime);
                    bencher.iter(|| native_dcc5c3b2f6d6107f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCC5C3B2F6D6107F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcc5c3b2f6d6107f(regime);
                    bencher.iter(|| rust_dcc5c3b2f6d6107f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCC5C3B2F6D6107F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcc5c3b2f6d6107f(regime);
                    bencher.iter(|| reference_dcc5c3b2f6d6107f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8D921F2316B1FEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8d921f2316b1feb(regime);
                    bencher.iter(|| native_a8d921f2316b1feb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8D921F2316B1FEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8d921f2316b1feb(regime);
                    bencher.iter(|| rust_a8d921f2316b1feb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8D921F2316B1FEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8d921f2316b1feb(regime);
                    bencher.iter(|| reference_a8d921f2316b1feb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D97FA4ED3B3870D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d97fa4ed3b3870d2(regime);
                    bencher.iter(|| native_d97fa4ed3b3870d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D97FA4ED3B3870D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d97fa4ed3b3870d2(regime);
                    bencher.iter(|| rust_d97fa4ed3b3870d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D97FA4ED3B3870D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d97fa4ed3b3870d2(regime);
                    bencher.iter(|| reference_d97fa4ed3b3870d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E84F1BCDD7097B21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e84f1bcdd7097b21(regime);
                    bencher.iter(|| rust_e84f1bcdd7097b21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E84F1BCDD7097B21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e84f1bcdd7097b21(regime);
                    bencher.iter(|| reference_e84f1bcdd7097b21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_512AA08036227749.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_512aa08036227749(regime);
                    bencher.iter(|| native_512aa08036227749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_512AA08036227749.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_512aa08036227749(regime);
                    bencher.iter(|| rust_512aa08036227749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_512AA08036227749.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_512aa08036227749(regime);
                    bencher.iter(|| reference_512aa08036227749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79EBEFD25CC15CD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79ebefd25cc15cd8(regime);
                    bencher.iter(|| native_79ebefd25cc15cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79EBEFD25CC15CD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79ebefd25cc15cd8(regime);
                    bencher.iter(|| rust_79ebefd25cc15cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79EBEFD25CC15CD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79ebefd25cc15cd8(regime);
                    bencher.iter(|| reference_79ebefd25cc15cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F66E358FAAA1758D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f66e358faaa1758d(regime);
                    bencher.iter(|| native_f66e358faaa1758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F66E358FAAA1758D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f66e358faaa1758d(regime);
                    bencher.iter(|| rust_f66e358faaa1758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F66E358FAAA1758D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f66e358faaa1758d(regime);
                    bencher.iter(|| reference_f66e358faaa1758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FB7997A880DA202.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fb7997a880da202(regime);
                    bencher.iter(|| rust_6fb7997a880da202(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FB7997A880DA202.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fb7997a880da202(regime);
                    bencher.iter(|| reference_6fb7997a880da202(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2A64D60CABF8C33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2a64d60cabf8c33(regime);
                    bencher.iter(|| rust_b2a64d60cabf8c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2A64D60CABF8C33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2a64d60cabf8c33(regime);
                    bencher.iter(|| reference_b2a64d60cabf8c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F86A5721322285B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f86a5721322285b(regime);
                    bencher.iter(|| native_2f86a5721322285b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F86A5721322285B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f86a5721322285b(regime);
                    bencher.iter(|| rust_2f86a5721322285b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F86A5721322285B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f86a5721322285b(regime);
                    bencher.iter(|| reference_2f86a5721322285b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F620B2124FB5BC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f620b2124fb5bc5(regime);
                    bencher.iter(|| rust_5f620b2124fb5bc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F620B2124FB5BC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f620b2124fb5bc5(regime);
                    bencher.iter(|| reference_5f620b2124fb5bc5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_2F9D5528A553939C , REFERENCE_2F9D5528A553939C , NATIVE_36CE1B1D73FA7A7A , RUST_36CE1B1D73FA7A7A , REFERENCE_36CE1B1D73FA7A7A , NATIVE_7B867F2B2EAC7675 , RUST_7B867F2B2EAC7675 , REFERENCE_7B867F2B2EAC7675 , NATIVE_C8B5744A80D9CBAB , RUST_C8B5744A80D9CBAB , REFERENCE_C8B5744A80D9CBAB , NATIVE_4491435B8FEA1462 , RUST_4491435B8FEA1462 , REFERENCE_4491435B8FEA1462 , RUST_90B483DEEB9A99D1 , REFERENCE_90B483DEEB9A99D1 , RUST_278625E9BBBD3D05 , REFERENCE_278625E9BBBD3D05 , RUST_7DDF26623B7A7747 , REFERENCE_7DDF26623B7A7747 , NATIVE_411788EC5FB2BCF6 , RUST_411788EC5FB2BCF6 , REFERENCE_411788EC5FB2BCF6 , NATIVE_D957C7893C00EF92 , RUST_D957C7893C00EF92 , REFERENCE_D957C7893C00EF92 , RUST_2F39D9DE8D7A8A46 , REFERENCE_2F39D9DE8D7A8A46 , NATIVE_7ABA6D7B0EEDABC0 , RUST_7ABA6D7B0EEDABC0 , REFERENCE_7ABA6D7B0EEDABC0 , NATIVE_AA4499D72BF08D67 , RUST_AA4499D72BF08D67 , REFERENCE_AA4499D72BF08D67 , RUST_7FE7AC93FE1592F2 , REFERENCE_7FE7AC93FE1592F2 , NATIVE_64FDFC8F6C0DB3AA , RUST_64FDFC8F6C0DB3AA , REFERENCE_64FDFC8F6C0DB3AA , RUST_23E8D1D8D2B5BF34 , REFERENCE_23E8D1D8D2B5BF34 , RUST_2D09624330F0FA94 , REFERENCE_2D09624330F0FA94 , NATIVE_171B2FAFAEA4AFD7 , RUST_171B2FAFAEA4AFD7 , REFERENCE_171B2FAFAEA4AFD7 , NATIVE_ABF93EEC9EDF5886 , RUST_ABF93EEC9EDF5886 , REFERENCE_ABF93EEC9EDF5886 , NATIVE_522D66AE61633226 , RUST_522D66AE61633226 , REFERENCE_522D66AE61633226 , NATIVE_F4A3D2BDD81D5725 , RUST_F4A3D2BDD81D5725 , REFERENCE_F4A3D2BDD81D5725 , NATIVE_DCC5C3B2F6D6107F , RUST_DCC5C3B2F6D6107F , REFERENCE_DCC5C3B2F6D6107F , NATIVE_A8D921F2316B1FEB , RUST_A8D921F2316B1FEB , REFERENCE_A8D921F2316B1FEB , NATIVE_D97FA4ED3B3870D2 , RUST_D97FA4ED3B3870D2 , REFERENCE_D97FA4ED3B3870D2 , RUST_E84F1BCDD7097B21 , REFERENCE_E84F1BCDD7097B21 , NATIVE_512AA08036227749 , RUST_512AA08036227749 , REFERENCE_512AA08036227749 , NATIVE_79EBEFD25CC15CD8 , RUST_79EBEFD25CC15CD8 , REFERENCE_79EBEFD25CC15CD8 , NATIVE_F66E358FAAA1758D , RUST_F66E358FAAA1758D , REFERENCE_F66E358FAAA1758D , RUST_6FB7997A880DA202 , REFERENCE_6FB7997A880DA202 , RUST_B2A64D60CABF8C33 , REFERENCE_B2A64D60CABF8C33 , NATIVE_2F86A5721322285B , RUST_2F86A5721322285B , REFERENCE_2F86A5721322285B , RUST_5F620B2124FB5BC5 , REFERENCE_5F620B2124FB5BC5] , } , } ,);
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
