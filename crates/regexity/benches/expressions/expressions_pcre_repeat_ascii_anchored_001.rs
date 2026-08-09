//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^([0-9\\.,]{8})$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([0-9\\.,]{8})$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^([0-9a-f]{8})$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([0-9a-f]{8})$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^([0-9]{4})[-/]([0-9]{1,2})[-/]([0-9]{1,2})$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^([0-9]{4})[-/]([0-9]{1,2})[-/]([0-9]{1,2})$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^([0-9]{4})-W([0-9]{2})", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^([0-9]{4})-W([0-9]{2})", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^([0-9]{4})\\-([0-9]{2})", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^([0-9]{4})\\-([0-9]{2})", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([a-zA-Z0-9]*):", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([a-zA-Z0-9]*):", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[dD][89abAB][0-9a-fA-F]{2}", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[dD][89abAB][0-9a-fA-F]{2}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[dD][c-fC-F][0-9a-fA-F]{2}", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[dD][c-fC-F][0-9a-fA-F]{2}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-z][a-z0-9_]+$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-z][a-z0-9_]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^[\\-\\+][0-9]{3},[\\-\\+][0-9]{3},[NW]$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^[\\-\\+][0-9]{3},[\\-\\+][0-9]{3},[NW]$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[-a-zA-Z][-a-zA-Z0-9]*", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[-a-zA-Z][-a-zA-Z0-9]*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-z][a-z0-9\\-_]*$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-z][a-z0-9\\-_]*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\A[a-z_0-9][a-z_0-9\\/]*\\z", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\A[a-z_0-9][a-z_0-9\\/]*\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[0-9][0-9a-zA-Z_.-]*$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[0-9][0-9a-zA-Z_.-]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[A-Za-z][A-Za-z0-9_:.\\-]*$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[A-Za-z][A-Za-z0-9_:.\\-]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-zA-Z][a-zA-Z0-9+.-]*$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-zA-Z][a-zA-Z0-9+.-]*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[A-Za-z][0-9A-Za-z+\\-.]*$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[A-Za-z][0-9A-Za-z+\\-.]*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-z][0-9a-z\\-]*$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-z][0-9a-z\\-]*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[a-zA-Z][a-zA-Z0-9:_-]*[a-zA-Z0-9]?$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[a-zA-Z][a-zA-Z0-9:_-]*[a-zA-Z0-9]?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[a-z][a-z0-9+.-]*:?//", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[a-z][a-z0-9+.-]*:?//", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-z][a-z0-9+.\\-]*:", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-z][a-z0-9+.\\-]*:", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[a-z][a-z0-9+\\-.]*\\://", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[a-z][a-z0-9+\\-.]*\\://", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-z][a-z0-9+.\\-]*://", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-z][a-z0-9+.\\-]*://", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-zA-Z]([a-zA-Z0-9_]){0,59}$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-zA-Z]([a-zA-Z0-9_]){0,59}$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[a-zA-Z][a-zA-Z0-9_]{0,63}$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[a-zA-Z][a-zA-Z0-9_]{0,63}$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[01]_[0-9]+$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[01]_[0-9]+$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[a-zA-Z]:[/\\\\]?", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[a-zA-Z]:[/\\\\]?", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[a-z0-9-]+?\\.php", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[a-z0-9-]+?\\.php", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^([a-zA-Z0-9-\\.])+$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^([a-zA-Z0-9-\\.])+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^([a-zA-Z0-9-])+$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([a-zA-Z0-9-])+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[0-9.]+(?P<unit>[a-z%]+)$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[0-9.]+(?P<unit>[a-z%]+)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9653usize,
        id: "7a23f9c64a77babe",
        pattern: "^([0-9\\.,]{8})$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.apetag.php",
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
        index: 9689usize,
        id: "b468d080fb8305e8",
        pattern: "^([0-9a-f]{8})$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 9677usize,
        id: "70d04715cffcb760",
        pattern: "^([0-9]{4})[-/]([0-9]{1,2})[-/]([0-9]{1,2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/search.php",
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
        index: 9676usize,
        id: "0ec383788c22a8f7",
        pattern: "^([0-9]{4})-W([0-9]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/DateStep.php",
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
        index: 9678usize,
        id: "c82a093e221017dc",
        pattern: "^([0-9]{4})\\-([0-9]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/rewrite.php",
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
        index: 9841usize,
        id: "5a2fcd2e7f690882",
        pattern: "^([a-zA-Z0-9]*):",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 11668usize,
        id: "91c0afc6968c6d6c",
        pattern: "^[dD][89abAB][0-9a-fA-F]{2}",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/JSON/PP.pm",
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
        index: 11669usize,
        id: "e390b95a59126e99",
        pattern: "^[dD][c-fC-F][0-9a-fA-F]{2}",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/JSON/PP.pm",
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
        index: 11646usize,
        id: "c322a6a12f250203",
        pattern: "^[a-z][a-z0-9_]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/dashboard/classes/ReportMetric.php",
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
        index: 11235usize,
        id: "0729280c5e105f06",
        pattern: "^[\\-\\+][0-9]{3},[\\-\\+][0-9]{3},[NW]$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.apetag.php",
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
        index: 11007usize,
        id: "f82c3915f0832cd9",
        pattern: "^[-a-zA-Z][-a-zA-Z0-9]*",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/link/src/AttributeXss.php",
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
        index: 11642usize,
        id: "39369e9f5a4853a1",
        pattern: "^[a-z][a-z0-9\\-_]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/base/Module.php",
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
        index: 7168usize,
        id: "8b27f3fd1f642365",
        pattern: "\\A[a-z_0-9][a-z_0-9\\/]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/routing/mapper.rb",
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
        index: 11059usize,
        id: "a2784bd41a33d4ab",
        pattern: "^[0-9][0-9a-zA-Z_.-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/UpdateCheck.php",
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
        index: 11208usize,
        id: "bcee5fb34d438cc3",
        pattern: "^[A-Za-z][A-Za-z0-9_:.\\-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Media/Traits/MediaObjectTrait.php",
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
        index: 11564usize,
        id: "bd51186846774285",
        pattern: "^[a-zA-Z][a-zA-Z0-9+.-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Grav.php",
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
        index: 11201usize,
        id: "c2145f04ca581b15",
        pattern: "^[A-Za-z][0-9A-Za-z+\\-.]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Iri.php",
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
        index: 11630usize,
        id: "e363ed269d583568",
        pattern: "^[a-z][0-9a-z\\-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/ckeditor5/src/HTMLRestrictions.php",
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
        index: 11570usize,
        id: "f023e5eac9a6f730",
        pattern: "^[a-zA-Z][a-zA-Z0-9:_-]*[a-zA-Z0-9]?$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Template/Loader/ComponentLoader.php",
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
        index: 11635usize,
        id: "58fb13113576d332",
        pattern: "^[a-z][a-z0-9+.-]*:?//",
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
        index: 11637usize,
        id: "258785ae36417499",
        pattern: "^[a-z][a-z0-9+.\\-]*:",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HtmlSanitizer/TextSanitizer/UrlSanitizer.php",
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
        index: 11639usize,
        id: "495e353ea77f0993",
        pattern: "^[a-z][a-z0-9+\\-.]*\\://",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Routing/Router.php",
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
        index: 11638usize,
        id: "ac3cfe85a4655c37",
        pattern: "^[a-z][a-z0-9+.\\-]*://",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/system/classes/ResizeImages.php",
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
        index: 11551usize,
        id: "d61c50f02d059399",
        pattern: "^[a-zA-Z]([a-zA-Z0-9_]){0,59}$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Plugin/Manager.php",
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
        index: 11577usize,
        id: "3028a7971863d2d3",
        pattern: "^[a-zA-Z][a-zA-Z0-9_]{0,63}$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/DbHelper.php",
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
        index: 11542usize,
        id: "911410e57ceabfc2",
        pattern: "^[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/github_packages.rb",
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
        index: 11128usize,
        id: "b20ea5107d9554dc",
        pattern: "^[01]_[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11556usize,
        id: "73449688c65d6ff7",
        pattern: "^[a-zA-Z]:[/\\\\]?",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-cli/src/repl.rs#L1611",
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
        index: 11443usize,
        id: "0661cc4d72a97df6",
        pattern: "^[a-z0-9-]+?\\.php",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 9835usize,
        id: "bdbea342ad0e9142",
        pattern: "^([a-zA-Z0-9-\\.])+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 9836usize,
        id: "cca1ecabf6eff904",
        pattern: "^([a-zA-Z0-9-])+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/network/site-new.php",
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
        index: 11022usize,
        id: "a123b135a0675564",
        pattern: "^[0-9.]+(?P<unit>[a-z%]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/blocks/tag-cloud.php",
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
    fn setup_native_7a23f9c64a77babe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A23F9C64A77BABE,
        GROUP_NAME,
        "count_pcre_0_9_8_7a23f9c64a77babe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a23f9c64a77babe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a23f9c64a77babe)]
    fn native_7a23f9c64a77babe(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a23f9c64a77babe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a23f9c64a77babe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7A23F9C64A77BABE, GROUP_NAME, "count_rust_0_9_8_7a23f9c64a77babe")]
    #[bench::empty(args = (0usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a23f9c64a77babe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a23f9c64a77babe)]
    fn rust_7a23f9c64a77babe(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a23f9c64a77babe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a23f9c64a77babe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A23F9C64A77BABE,
        GROUP_NAME,
        "count_rust_0_9_8_7a23f9c64a77babe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a23f9c64a77babe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a23f9c64a77babe)]
    fn reference_7a23f9c64a77babe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a23f9c64a77babe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b468d080fb8305e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B468D080FB8305E8,
        GROUP_NAME,
        "count_pcre_0_9a_f_8_b468d080fb8305e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b468d080fb8305e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b468d080fb8305e8)]
    fn native_b468d080fb8305e8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b468d080fb8305e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b468d080fb8305e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B468D080FB8305E8,
        GROUP_NAME,
        "count_rust_0_9a_f_8_b468d080fb8305e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b468d080fb8305e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b468d080fb8305e8)]
    fn rust_b468d080fb8305e8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b468d080fb8305e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b468d080fb8305e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B468D080FB8305E8,
        GROUP_NAME,
        "count_rust_0_9a_f_8_b468d080fb8305e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b468d080fb8305e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b468d080fb8305e8)]
    fn reference_b468d080fb8305e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b468d080fb8305e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70d04715cffcb760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70D04715CFFCB760,
        GROUP_NAME,
        "count_pcre_0_9_4_0_70d04715cffcb760"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70d04715cffcb760)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70d04715cffcb760)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70d04715cffcb760)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70d04715cffcb760)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70d04715cffcb760)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70d04715cffcb760)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70d04715cffcb760)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70d04715cffcb760)]
    #[bench::space_run(args = (8usize), setup = setup_native_70d04715cffcb760)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70d04715cffcb760)]
    #[bench::alternating(args = (10usize), setup = setup_native_70d04715cffcb760)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70d04715cffcb760)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70d04715cffcb760)]
    fn native_70d04715cffcb760(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70d04715cffcb760"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70d04715cffcb760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70D04715CFFCB760,
        GROUP_NAME,
        "count_rust_0_9_4_0_70d04715cffcb760"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70d04715cffcb760)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70d04715cffcb760)]
    fn rust_70d04715cffcb760(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70d04715cffcb760"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70d04715cffcb760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70D04715CFFCB760,
        GROUP_NAME,
        "count_rust_0_9_4_0_70d04715cffcb760"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70d04715cffcb760)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70d04715cffcb760)]
    fn reference_70d04715cffcb760(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70d04715cffcb760"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ec383788c22a8f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EC383788C22A8F7,
        GROUP_NAME,
        "count_rust_0_9_4_w_0ec383788c22a8f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ec383788c22a8f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ec383788c22a8f7)]
    fn rust_0ec383788c22a8f7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ec383788c22a8f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ec383788c22a8f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EC383788C22A8F7,
        GROUP_NAME,
        "count_rust_0_9_4_w_0ec383788c22a8f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ec383788c22a8f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ec383788c22a8f7)]
    fn reference_0ec383788c22a8f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ec383788c22a8f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c82a093e221017dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C82A093E221017DC,
        GROUP_NAME,
        "count_rust_0_9_4_0_c82a093e221017dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c82a093e221017dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c82a093e221017dc)]
    fn rust_c82a093e221017dc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c82a093e221017dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c82a093e221017dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C82A093E221017DC,
        GROUP_NAME,
        "count_rust_0_9_4_0_c82a093e221017dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c82a093e221017dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c82a093e221017dc)]
    fn reference_c82a093e221017dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c82a093e221017dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a2fcd2e7f690882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A2FCD2E7F690882,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5a2fcd2e7f690882"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a2fcd2e7f690882)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a2fcd2e7f690882)]
    fn rust_5a2fcd2e7f690882(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a2fcd2e7f690882"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a2fcd2e7f690882(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A2FCD2E7F690882,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5a2fcd2e7f690882"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a2fcd2e7f690882)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a2fcd2e7f690882)]
    fn reference_5a2fcd2e7f690882(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a2fcd2e7f690882"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91c0afc6968c6d6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91C0AFC6968C6D6C,
        GROUP_NAME,
        "count_rust_dd_89abab_0_9a_91c0afc6968c6d6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91c0afc6968c6d6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91c0afc6968c6d6c)]
    fn rust_91c0afc6968c6d6c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91c0afc6968c6d6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91c0afc6968c6d6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91C0AFC6968C6D6C,
        GROUP_NAME,
        "count_rust_dd_89abab_0_9a_91c0afc6968c6d6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91c0afc6968c6d6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91c0afc6968c6d6c)]
    fn reference_91c0afc6968c6d6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91c0afc6968c6d6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e390b95a59126e99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E390B95A59126E99,
        GROUP_NAME,
        "count_rust_dd_c_fc_f_e390b95a59126e99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e390b95a59126e99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e390b95a59126e99)]
    fn rust_e390b95a59126e99(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e390b95a59126e99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e390b95a59126e99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E390B95A59126E99,
        GROUP_NAME,
        "count_rust_dd_c_fc_f_e390b95a59126e99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e390b95a59126e99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e390b95a59126e99)]
    fn reference_e390b95a59126e99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e390b95a59126e99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c322a6a12f250203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C322A6A12F250203,
        GROUP_NAME,
        "count_pcre_a_z_a_z0_c322a6a12f250203"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c322a6a12f250203)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c322a6a12f250203)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c322a6a12f250203)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c322a6a12f250203)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c322a6a12f250203)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c322a6a12f250203)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c322a6a12f250203)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c322a6a12f250203)]
    #[bench::space_run(args = (8usize), setup = setup_native_c322a6a12f250203)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c322a6a12f250203)]
    #[bench::alternating(args = (10usize), setup = setup_native_c322a6a12f250203)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c322a6a12f250203)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c322a6a12f250203)]
    fn native_c322a6a12f250203(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c322a6a12f250203"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c322a6a12f250203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C322A6A12F250203,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c322a6a12f250203"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c322a6a12f250203)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c322a6a12f250203)]
    fn rust_c322a6a12f250203(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c322a6a12f250203"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c322a6a12f250203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C322A6A12F250203,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c322a6a12f250203"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c322a6a12f250203)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c322a6a12f250203)]
    fn reference_c322a6a12f250203(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c322a6a12f250203"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0729280c5e105f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0729280C5E105F06,
        GROUP_NAME,
        "count_pcre_0_9_3_0_0729280c5e105f06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0729280c5e105f06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0729280c5e105f06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0729280c5e105f06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0729280c5e105f06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0729280c5e105f06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0729280c5e105f06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0729280c5e105f06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0729280c5e105f06)]
    #[bench::space_run(args = (8usize), setup = setup_native_0729280c5e105f06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0729280c5e105f06)]
    #[bench::alternating(args = (10usize), setup = setup_native_0729280c5e105f06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0729280c5e105f06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0729280c5e105f06)]
    fn native_0729280c5e105f06(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0729280c5e105f06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0729280c5e105f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0729280C5E105F06,
        GROUP_NAME,
        "count_rust_0_9_3_0_0729280c5e105f06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0729280c5e105f06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0729280c5e105f06)]
    fn rust_0729280c5e105f06(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0729280c5e105f06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0729280c5e105f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0729280C5E105F06,
        GROUP_NAME,
        "count_rust_0_9_3_0_0729280c5e105f06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0729280c5e105f06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0729280c5e105f06)]
    fn reference_0729280c5e105f06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0729280c5e105f06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f82c3915f0832cd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F82C3915F0832CD9,
        GROUP_NAME,
        "count_rust_a_za_z_a_f82c3915f0832cd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f82c3915f0832cd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f82c3915f0832cd9)]
    fn rust_f82c3915f0832cd9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f82c3915f0832cd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f82c3915f0832cd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F82C3915F0832CD9,
        GROUP_NAME,
        "count_rust_a_za_z_a_f82c3915f0832cd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f82c3915f0832cd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f82c3915f0832cd9)]
    fn reference_f82c3915f0832cd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f82c3915f0832cd9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39369e9f5a4853a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39369E9F5A4853A1,
        GROUP_NAME,
        "count_pcre_a_z_a_z0_39369e9f5a4853a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39369e9f5a4853a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39369e9f5a4853a1)]
    fn native_39369e9f5a4853a1(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39369e9f5a4853a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39369e9f5a4853a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39369E9F5A4853A1,
        GROUP_NAME,
        "count_rust_a_z_a_z0_39369e9f5a4853a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39369e9f5a4853a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39369e9f5a4853a1)]
    fn rust_39369e9f5a4853a1(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39369e9f5a4853a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39369e9f5a4853a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39369E9F5A4853A1,
        GROUP_NAME,
        "count_rust_a_z_a_z0_39369e9f5a4853a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39369e9f5a4853a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39369e9f5a4853a1)]
    fn reference_39369e9f5a4853a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39369e9f5a4853a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b27f3fd1f642365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B27F3FD1F642365,
        GROUP_NAME,
        "count_rust_a_a_z_0_8b27f3fd1f642365"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b27f3fd1f642365)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b27f3fd1f642365)]
    fn rust_8b27f3fd1f642365(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b27f3fd1f642365"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b27f3fd1f642365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B27F3FD1F642365,
        GROUP_NAME,
        "count_rust_a_a_z_0_8b27f3fd1f642365"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b27f3fd1f642365)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b27f3fd1f642365)]
    fn reference_8b27f3fd1f642365(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b27f3fd1f642365"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2784bd41a33d4ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2784BD41A33D4AB,
        GROUP_NAME,
        "count_pcre_0_9_0_9a_a2784bd41a33d4ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2784bd41a33d4ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2784bd41a33d4ab)]
    fn native_a2784bd41a33d4ab(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2784bd41a33d4ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2784bd41a33d4ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2784BD41A33D4AB,
        GROUP_NAME,
        "count_rust_0_9_0_9a_a2784bd41a33d4ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2784bd41a33d4ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2784bd41a33d4ab)]
    fn rust_a2784bd41a33d4ab(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2784bd41a33d4ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2784bd41a33d4ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2784BD41A33D4AB,
        GROUP_NAME,
        "count_rust_0_9_0_9a_a2784bd41a33d4ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2784bd41a33d4ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2784bd41a33d4ab)]
    fn reference_a2784bd41a33d4ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2784bd41a33d4ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bcee5fb34d438cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCEE5FB34D438CC3,
        GROUP_NAME,
        "count_pcre_a_za_z_a_bcee5fb34d438cc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bcee5fb34d438cc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bcee5fb34d438cc3)]
    fn native_bcee5fb34d438cc3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bcee5fb34d438cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcee5fb34d438cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCEE5FB34D438CC3,
        GROUP_NAME,
        "count_rust_a_za_z_a_bcee5fb34d438cc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcee5fb34d438cc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcee5fb34d438cc3)]
    fn rust_bcee5fb34d438cc3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcee5fb34d438cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcee5fb34d438cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCEE5FB34D438CC3,
        GROUP_NAME,
        "count_rust_a_za_z_a_bcee5fb34d438cc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcee5fb34d438cc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcee5fb34d438cc3)]
    fn reference_bcee5fb34d438cc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcee5fb34d438cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd51186846774285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD51186846774285,
        GROUP_NAME,
        "count_pcre_a_za_z_a_bd51186846774285"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd51186846774285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd51186846774285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd51186846774285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd51186846774285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd51186846774285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd51186846774285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd51186846774285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd51186846774285)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd51186846774285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd51186846774285)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd51186846774285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd51186846774285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd51186846774285)]
    fn native_bd51186846774285(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd51186846774285"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd51186846774285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD51186846774285,
        GROUP_NAME,
        "count_rust_a_za_z_a_bd51186846774285"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd51186846774285)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd51186846774285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd51186846774285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd51186846774285)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd51186846774285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd51186846774285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd51186846774285)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd51186846774285)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd51186846774285)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd51186846774285)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd51186846774285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd51186846774285)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd51186846774285)]
    fn rust_bd51186846774285(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd51186846774285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd51186846774285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD51186846774285,
        GROUP_NAME,
        "count_rust_a_za_z_a_bd51186846774285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd51186846774285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd51186846774285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd51186846774285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd51186846774285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd51186846774285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd51186846774285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd51186846774285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd51186846774285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd51186846774285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd51186846774285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd51186846774285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd51186846774285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd51186846774285)]
    fn reference_bd51186846774285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd51186846774285"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2145f04ca581b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2145F04CA581B15,
        GROUP_NAME,
        "count_pcre_a_za_z_0_c2145f04ca581b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2145f04ca581b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2145f04ca581b15)]
    fn native_c2145f04ca581b15(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2145f04ca581b15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2145f04ca581b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2145F04CA581B15,
        GROUP_NAME,
        "count_rust_a_za_z_0_c2145f04ca581b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2145f04ca581b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2145f04ca581b15)]
    fn rust_c2145f04ca581b15(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2145f04ca581b15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2145f04ca581b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2145F04CA581B15,
        GROUP_NAME,
        "count_rust_a_za_z_0_c2145f04ca581b15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2145f04ca581b15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2145f04ca581b15)]
    fn reference_c2145f04ca581b15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2145f04ca581b15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e363ed269d583568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E363ED269D583568,
        GROUP_NAME,
        "count_pcre_a_z_0_9a_e363ed269d583568"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e363ed269d583568)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e363ed269d583568)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e363ed269d583568)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e363ed269d583568)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e363ed269d583568)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e363ed269d583568)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e363ed269d583568)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e363ed269d583568)]
    #[bench::space_run(args = (8usize), setup = setup_native_e363ed269d583568)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e363ed269d583568)]
    #[bench::alternating(args = (10usize), setup = setup_native_e363ed269d583568)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e363ed269d583568)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e363ed269d583568)]
    fn native_e363ed269d583568(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e363ed269d583568"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e363ed269d583568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E363ED269D583568,
        GROUP_NAME,
        "count_rust_a_z_0_9a_e363ed269d583568"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e363ed269d583568)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e363ed269d583568)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e363ed269d583568)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e363ed269d583568)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e363ed269d583568)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e363ed269d583568)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e363ed269d583568)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e363ed269d583568)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e363ed269d583568)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e363ed269d583568)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e363ed269d583568)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e363ed269d583568)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e363ed269d583568)]
    fn rust_e363ed269d583568(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e363ed269d583568"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e363ed269d583568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E363ED269D583568,
        GROUP_NAME,
        "count_rust_a_z_0_9a_e363ed269d583568"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e363ed269d583568)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e363ed269d583568)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e363ed269d583568)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e363ed269d583568)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e363ed269d583568)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e363ed269d583568)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e363ed269d583568)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e363ed269d583568)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e363ed269d583568)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e363ed269d583568)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e363ed269d583568)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e363ed269d583568)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e363ed269d583568)]
    fn reference_e363ed269d583568(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e363ed269d583568"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f023e5eac9a6f730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F023E5EAC9A6F730,
        GROUP_NAME,
        "count_pcre_a_za_z_a_f023e5eac9a6f730"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::space_run(args = (8usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::alternating(args = (10usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f023e5eac9a6f730)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f023e5eac9a6f730)]
    fn native_f023e5eac9a6f730(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f023e5eac9a6f730"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f023e5eac9a6f730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F023E5EAC9A6F730,
        GROUP_NAME,
        "count_rust_a_za_z_a_f023e5eac9a6f730"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f023e5eac9a6f730)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f023e5eac9a6f730)]
    fn rust_f023e5eac9a6f730(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f023e5eac9a6f730"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f023e5eac9a6f730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F023E5EAC9A6F730,
        GROUP_NAME,
        "count_rust_a_za_z_a_f023e5eac9a6f730"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f023e5eac9a6f730)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f023e5eac9a6f730)]
    fn reference_f023e5eac9a6f730(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f023e5eac9a6f730"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58fb13113576d332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58FB13113576D332,
        GROUP_NAME,
        "count_rust_a_z_a_z0_58fb13113576d332"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58fb13113576d332)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58fb13113576d332)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58fb13113576d332)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58fb13113576d332)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58fb13113576d332)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58fb13113576d332)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58fb13113576d332)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58fb13113576d332)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58fb13113576d332)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58fb13113576d332)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58fb13113576d332)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58fb13113576d332)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58fb13113576d332)]
    fn rust_58fb13113576d332(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58fb13113576d332"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58fb13113576d332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58FB13113576D332,
        GROUP_NAME,
        "count_rust_a_z_a_z0_58fb13113576d332"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58fb13113576d332)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58fb13113576d332)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58fb13113576d332)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58fb13113576d332)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58fb13113576d332)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58fb13113576d332)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58fb13113576d332)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58fb13113576d332)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58fb13113576d332)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58fb13113576d332)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58fb13113576d332)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58fb13113576d332)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58fb13113576d332)]
    fn reference_58fb13113576d332(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58fb13113576d332"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_258785ae36417499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_258785AE36417499,
        GROUP_NAME,
        "count_rust_a_z_a_z0_258785ae36417499"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_258785ae36417499)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_258785ae36417499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_258785ae36417499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_258785ae36417499)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_258785ae36417499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_258785ae36417499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_258785ae36417499)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_258785ae36417499)]
    #[bench::space_run(args = (8usize), setup = setup_rust_258785ae36417499)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_258785ae36417499)]
    #[bench::alternating(args = (10usize), setup = setup_rust_258785ae36417499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_258785ae36417499)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_258785ae36417499)]
    fn rust_258785ae36417499(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_258785ae36417499"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_258785ae36417499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_258785AE36417499,
        GROUP_NAME,
        "count_rust_a_z_a_z0_258785ae36417499"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_258785ae36417499)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_258785ae36417499)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_258785ae36417499)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_258785ae36417499)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_258785ae36417499)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_258785ae36417499)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_258785ae36417499)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_258785ae36417499)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_258785ae36417499)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_258785ae36417499)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_258785ae36417499)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_258785ae36417499)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_258785ae36417499)]
    fn reference_258785ae36417499(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_258785ae36417499"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_495e353ea77f0993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_495E353EA77F0993,
        GROUP_NAME,
        "count_rust_a_z_a_z0_495e353ea77f0993"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::space_run(args = (8usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::alternating(args = (10usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_495e353ea77f0993)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_495e353ea77f0993)]
    fn rust_495e353ea77f0993(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_495e353ea77f0993"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_495e353ea77f0993(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_495E353EA77F0993,
        GROUP_NAME,
        "count_rust_a_z_a_z0_495e353ea77f0993"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_495e353ea77f0993)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_495e353ea77f0993)]
    fn reference_495e353ea77f0993(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_495e353ea77f0993"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac3cfe85a4655c37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC3CFE85A4655C37,
        GROUP_NAME,
        "count_rust_a_z_a_z0_ac3cfe85a4655c37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac3cfe85a4655c37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac3cfe85a4655c37)]
    fn rust_ac3cfe85a4655c37(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac3cfe85a4655c37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac3cfe85a4655c37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC3CFE85A4655C37,
        GROUP_NAME,
        "count_rust_a_z_a_z0_ac3cfe85a4655c37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac3cfe85a4655c37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac3cfe85a4655c37)]
    fn reference_ac3cfe85a4655c37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac3cfe85a4655c37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d61c50f02d059399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D61C50F02D059399,
        GROUP_NAME,
        "count_pcre_a_za_z_a_d61c50f02d059399"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d61c50f02d059399)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d61c50f02d059399)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d61c50f02d059399)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d61c50f02d059399)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d61c50f02d059399)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d61c50f02d059399)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d61c50f02d059399)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d61c50f02d059399)]
    #[bench::space_run(args = (8usize), setup = setup_native_d61c50f02d059399)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d61c50f02d059399)]
    #[bench::alternating(args = (10usize), setup = setup_native_d61c50f02d059399)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d61c50f02d059399)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d61c50f02d059399)]
    fn native_d61c50f02d059399(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d61c50f02d059399"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d61c50f02d059399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D61C50F02D059399,
        GROUP_NAME,
        "count_rust_a_za_z_a_d61c50f02d059399"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d61c50f02d059399)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d61c50f02d059399)]
    fn rust_d61c50f02d059399(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d61c50f02d059399"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d61c50f02d059399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D61C50F02D059399,
        GROUP_NAME,
        "count_rust_a_za_z_a_d61c50f02d059399"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d61c50f02d059399)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d61c50f02d059399)]
    fn reference_d61c50f02d059399(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d61c50f02d059399"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3028a7971863d2d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3028A7971863D2D3,
        GROUP_NAME,
        "count_pcre_a_za_z_a_3028a7971863d2d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3028a7971863d2d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3028a7971863d2d3)]
    fn native_3028a7971863d2d3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3028a7971863d2d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3028a7971863d2d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3028A7971863D2D3,
        GROUP_NAME,
        "count_rust_a_za_z_a_3028a7971863d2d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3028a7971863d2d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3028a7971863d2d3)]
    fn rust_3028a7971863d2d3(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3028a7971863d2d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3028a7971863d2d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3028A7971863D2D3,
        GROUP_NAME,
        "count_rust_a_za_z_a_3028a7971863d2d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3028a7971863d2d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3028a7971863d2d3)]
    fn reference_3028a7971863d2d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3028a7971863d2d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_911410e57ceabfc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_911410E57CEABFC2,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_911410e57ceabfc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_911410e57ceabfc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_911410e57ceabfc2)]
    fn native_911410e57ceabfc2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_911410e57ceabfc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_911410e57ceabfc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_911410E57CEABFC2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_911410e57ceabfc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_911410e57ceabfc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_911410e57ceabfc2)]
    fn rust_911410e57ceabfc2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_911410e57ceabfc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_911410e57ceabfc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_911410E57CEABFC2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_911410e57ceabfc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_911410e57ceabfc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_911410e57ceabfc2)]
    fn reference_911410e57ceabfc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_911410e57ceabfc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b20ea5107d9554dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B20EA5107D9554DC,
        GROUP_NAME,
        "count_pcre_01_0_9_b20ea5107d9554dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b20ea5107d9554dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b20ea5107d9554dc)]
    fn native_b20ea5107d9554dc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b20ea5107d9554dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b20ea5107d9554dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B20EA5107D9554DC,
        GROUP_NAME,
        "count_rust_01_0_9_b20ea5107d9554dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b20ea5107d9554dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b20ea5107d9554dc)]
    fn rust_b20ea5107d9554dc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b20ea5107d9554dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b20ea5107d9554dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B20EA5107D9554DC,
        GROUP_NAME,
        "count_rust_01_0_9_b20ea5107d9554dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b20ea5107d9554dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b20ea5107d9554dc)]
    fn reference_b20ea5107d9554dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b20ea5107d9554dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73449688c65d6ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73449688C65D6FF7,
        GROUP_NAME,
        "count_rust_a_za_z_73449688c65d6ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73449688c65d6ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73449688c65d6ff7)]
    fn rust_73449688c65d6ff7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73449688c65d6ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73449688c65d6ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73449688C65D6FF7,
        GROUP_NAME,
        "count_rust_a_za_z_73449688c65d6ff7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73449688c65d6ff7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73449688c65d6ff7)]
    fn reference_73449688c65d6ff7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73449688c65d6ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0661cc4d72a97df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0661CC4D72A97DF6,
        GROUP_NAME,
        "count_rust_a_z0_9_php_0661cc4d72a97df6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0661cc4d72a97df6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0661cc4d72a97df6)]
    fn rust_0661cc4d72a97df6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0661cc4d72a97df6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0661cc4d72a97df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0661CC4D72A97DF6,
        GROUP_NAME,
        "count_rust_a_z0_9_php_0661cc4d72a97df6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0661cc4d72a97df6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0661cc4d72a97df6)]
    fn reference_0661cc4d72a97df6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0661cc4d72a97df6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdbea342ad0e9142(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDBEA342AD0E9142,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_bdbea342ad0e9142"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdbea342ad0e9142)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdbea342ad0e9142)]
    fn native_bdbea342ad0e9142(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdbea342ad0e9142"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdbea342ad0e9142(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDBEA342AD0E9142,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bdbea342ad0e9142"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdbea342ad0e9142)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdbea342ad0e9142)]
    fn rust_bdbea342ad0e9142(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdbea342ad0e9142"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdbea342ad0e9142(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDBEA342AD0E9142,
        GROUP_NAME,
        "count_rust_a_za_z0_9_bdbea342ad0e9142"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdbea342ad0e9142)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdbea342ad0e9142)]
    fn reference_bdbea342ad0e9142(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdbea342ad0e9142"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cca1ecabf6eff904(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCA1ECABF6EFF904,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_cca1ecabf6eff904"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::space_run(args = (8usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::alternating(args = (10usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cca1ecabf6eff904)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cca1ecabf6eff904)]
    fn native_cca1ecabf6eff904(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cca1ecabf6eff904"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cca1ecabf6eff904(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCA1ECABF6EFF904,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cca1ecabf6eff904"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cca1ecabf6eff904)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cca1ecabf6eff904)]
    fn rust_cca1ecabf6eff904(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cca1ecabf6eff904"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cca1ecabf6eff904(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCA1ECABF6EFF904,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cca1ecabf6eff904"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cca1ecabf6eff904)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cca1ecabf6eff904)]
    fn reference_cca1ecabf6eff904(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cca1ecabf6eff904"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a123b135a0675564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A123B135A0675564,
        GROUP_NAME,
        "count_pcre_0_9_p_unit_a123b135a0675564"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a123b135a0675564)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a123b135a0675564)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a123b135a0675564)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a123b135a0675564)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a123b135a0675564)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a123b135a0675564)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a123b135a0675564)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a123b135a0675564)]
    #[bench::space_run(args = (8usize), setup = setup_native_a123b135a0675564)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a123b135a0675564)]
    #[bench::alternating(args = (10usize), setup = setup_native_a123b135a0675564)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a123b135a0675564)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a123b135a0675564)]
    fn native_a123b135a0675564(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a123b135a0675564"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a123b135a0675564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A123B135A0675564,
        GROUP_NAME,
        "count_rust_0_9_p_unit_a123b135a0675564"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a123b135a0675564)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a123b135a0675564)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a123b135a0675564)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a123b135a0675564)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a123b135a0675564)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a123b135a0675564)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a123b135a0675564)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a123b135a0675564)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a123b135a0675564)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a123b135a0675564)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a123b135a0675564)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a123b135a0675564)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a123b135a0675564)]
    fn rust_a123b135a0675564(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a123b135a0675564"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a123b135a0675564(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A123B135A0675564,
        GROUP_NAME,
        "count_rust_0_9_p_unit_a123b135a0675564"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a123b135a0675564)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a123b135a0675564)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a123b135a0675564)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a123b135a0675564)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a123b135a0675564)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a123b135a0675564)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a123b135a0675564)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a123b135a0675564)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a123b135a0675564)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a123b135a0675564)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a123b135a0675564)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a123b135a0675564)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a123b135a0675564)]
    fn reference_a123b135a0675564(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a123b135a0675564"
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
                criterion::BenchmarkId::new(NATIVE_7A23F9C64A77BABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a23f9c64a77babe(regime);
                    bencher.iter(|| native_7a23f9c64a77babe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A23F9C64A77BABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a23f9c64a77babe(regime);
                    bencher.iter(|| rust_7a23f9c64a77babe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A23F9C64A77BABE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a23f9c64a77babe(regime);
                    bencher.iter(|| reference_7a23f9c64a77babe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B468D080FB8305E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b468d080fb8305e8(regime);
                    bencher.iter(|| native_b468d080fb8305e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B468D080FB8305E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b468d080fb8305e8(regime);
                    bencher.iter(|| rust_b468d080fb8305e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B468D080FB8305E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b468d080fb8305e8(regime);
                    bencher.iter(|| reference_b468d080fb8305e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70D04715CFFCB760.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70d04715cffcb760(regime);
                    bencher.iter(|| native_70d04715cffcb760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70D04715CFFCB760.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70d04715cffcb760(regime);
                    bencher.iter(|| rust_70d04715cffcb760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70D04715CFFCB760.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70d04715cffcb760(regime);
                    bencher.iter(|| reference_70d04715cffcb760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EC383788C22A8F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ec383788c22a8f7(regime);
                    bencher.iter(|| rust_0ec383788c22a8f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EC383788C22A8F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ec383788c22a8f7(regime);
                    bencher.iter(|| reference_0ec383788c22a8f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C82A093E221017DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c82a093e221017dc(regime);
                    bencher.iter(|| rust_c82a093e221017dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C82A093E221017DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c82a093e221017dc(regime);
                    bencher.iter(|| reference_c82a093e221017dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A2FCD2E7F690882.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a2fcd2e7f690882(regime);
                    bencher.iter(|| rust_5a2fcd2e7f690882(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A2FCD2E7F690882.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a2fcd2e7f690882(regime);
                    bencher.iter(|| reference_5a2fcd2e7f690882(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91C0AFC6968C6D6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91c0afc6968c6d6c(regime);
                    bencher.iter(|| rust_91c0afc6968c6d6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91C0AFC6968C6D6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91c0afc6968c6d6c(regime);
                    bencher.iter(|| reference_91c0afc6968c6d6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E390B95A59126E99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e390b95a59126e99(regime);
                    bencher.iter(|| rust_e390b95a59126e99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E390B95A59126E99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e390b95a59126e99(regime);
                    bencher.iter(|| reference_e390b95a59126e99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C322A6A12F250203.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c322a6a12f250203(regime);
                    bencher.iter(|| native_c322a6a12f250203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C322A6A12F250203.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c322a6a12f250203(regime);
                    bencher.iter(|| rust_c322a6a12f250203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C322A6A12F250203.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c322a6a12f250203(regime);
                    bencher.iter(|| reference_c322a6a12f250203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0729280C5E105F06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0729280c5e105f06(regime);
                    bencher.iter(|| native_0729280c5e105f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0729280C5E105F06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0729280c5e105f06(regime);
                    bencher.iter(|| rust_0729280c5e105f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0729280C5E105F06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0729280c5e105f06(regime);
                    bencher.iter(|| reference_0729280c5e105f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F82C3915F0832CD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f82c3915f0832cd9(regime);
                    bencher.iter(|| rust_f82c3915f0832cd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F82C3915F0832CD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f82c3915f0832cd9(regime);
                    bencher.iter(|| reference_f82c3915f0832cd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39369E9F5A4853A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39369e9f5a4853a1(regime);
                    bencher.iter(|| native_39369e9f5a4853a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39369E9F5A4853A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39369e9f5a4853a1(regime);
                    bencher.iter(|| rust_39369e9f5a4853a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39369E9F5A4853A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39369e9f5a4853a1(regime);
                    bencher.iter(|| reference_39369e9f5a4853a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B27F3FD1F642365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b27f3fd1f642365(regime);
                    bencher.iter(|| rust_8b27f3fd1f642365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B27F3FD1F642365.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b27f3fd1f642365(regime);
                    bencher.iter(|| reference_8b27f3fd1f642365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2784BD41A33D4AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2784bd41a33d4ab(regime);
                    bencher.iter(|| native_a2784bd41a33d4ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2784BD41A33D4AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2784bd41a33d4ab(regime);
                    bencher.iter(|| rust_a2784bd41a33d4ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2784BD41A33D4AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2784bd41a33d4ab(regime);
                    bencher.iter(|| reference_a2784bd41a33d4ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCEE5FB34D438CC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bcee5fb34d438cc3(regime);
                    bencher.iter(|| native_bcee5fb34d438cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCEE5FB34D438CC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcee5fb34d438cc3(regime);
                    bencher.iter(|| rust_bcee5fb34d438cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCEE5FB34D438CC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcee5fb34d438cc3(regime);
                    bencher.iter(|| reference_bcee5fb34d438cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD51186846774285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd51186846774285(regime);
                    bencher.iter(|| native_bd51186846774285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD51186846774285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd51186846774285(regime);
                    bencher.iter(|| rust_bd51186846774285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD51186846774285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd51186846774285(regime);
                    bencher.iter(|| reference_bd51186846774285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2145F04CA581B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2145f04ca581b15(regime);
                    bencher.iter(|| native_c2145f04ca581b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2145F04CA581B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2145f04ca581b15(regime);
                    bencher.iter(|| rust_c2145f04ca581b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2145F04CA581B15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2145f04ca581b15(regime);
                    bencher.iter(|| reference_c2145f04ca581b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E363ED269D583568.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e363ed269d583568(regime);
                    bencher.iter(|| native_e363ed269d583568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E363ED269D583568.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e363ed269d583568(regime);
                    bencher.iter(|| rust_e363ed269d583568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E363ED269D583568.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e363ed269d583568(regime);
                    bencher.iter(|| reference_e363ed269d583568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F023E5EAC9A6F730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f023e5eac9a6f730(regime);
                    bencher.iter(|| native_f023e5eac9a6f730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F023E5EAC9A6F730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f023e5eac9a6f730(regime);
                    bencher.iter(|| rust_f023e5eac9a6f730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F023E5EAC9A6F730.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f023e5eac9a6f730(regime);
                    bencher.iter(|| reference_f023e5eac9a6f730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58FB13113576D332.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58fb13113576d332(regime);
                    bencher.iter(|| rust_58fb13113576d332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58FB13113576D332.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58fb13113576d332(regime);
                    bencher.iter(|| reference_58fb13113576d332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_258785AE36417499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_258785ae36417499(regime);
                    bencher.iter(|| rust_258785ae36417499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_258785AE36417499.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_258785ae36417499(regime);
                    bencher.iter(|| reference_258785ae36417499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_495E353EA77F0993.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_495e353ea77f0993(regime);
                    bencher.iter(|| rust_495e353ea77f0993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_495E353EA77F0993.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_495e353ea77f0993(regime);
                    bencher.iter(|| reference_495e353ea77f0993(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC3CFE85A4655C37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac3cfe85a4655c37(regime);
                    bencher.iter(|| rust_ac3cfe85a4655c37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC3CFE85A4655C37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac3cfe85a4655c37(regime);
                    bencher.iter(|| reference_ac3cfe85a4655c37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D61C50F02D059399.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d61c50f02d059399(regime);
                    bencher.iter(|| native_d61c50f02d059399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D61C50F02D059399.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d61c50f02d059399(regime);
                    bencher.iter(|| rust_d61c50f02d059399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D61C50F02D059399.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d61c50f02d059399(regime);
                    bencher.iter(|| reference_d61c50f02d059399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3028A7971863D2D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3028a7971863d2d3(regime);
                    bencher.iter(|| native_3028a7971863d2d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3028A7971863D2D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3028a7971863d2d3(regime);
                    bencher.iter(|| rust_3028a7971863d2d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3028A7971863D2D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3028a7971863d2d3(regime);
                    bencher.iter(|| reference_3028a7971863d2d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_911410E57CEABFC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_911410e57ceabfc2(regime);
                    bencher.iter(|| native_911410e57ceabfc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_911410E57CEABFC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_911410e57ceabfc2(regime);
                    bencher.iter(|| rust_911410e57ceabfc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_911410E57CEABFC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_911410e57ceabfc2(regime);
                    bencher.iter(|| reference_911410e57ceabfc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B20EA5107D9554DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b20ea5107d9554dc(regime);
                    bencher.iter(|| native_b20ea5107d9554dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B20EA5107D9554DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b20ea5107d9554dc(regime);
                    bencher.iter(|| rust_b20ea5107d9554dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B20EA5107D9554DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b20ea5107d9554dc(regime);
                    bencher.iter(|| reference_b20ea5107d9554dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73449688C65D6FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73449688c65d6ff7(regime);
                    bencher.iter(|| rust_73449688c65d6ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73449688C65D6FF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73449688c65d6ff7(regime);
                    bencher.iter(|| reference_73449688c65d6ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0661CC4D72A97DF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0661cc4d72a97df6(regime);
                    bencher.iter(|| rust_0661cc4d72a97df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0661CC4D72A97DF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0661cc4d72a97df6(regime);
                    bencher.iter(|| reference_0661cc4d72a97df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDBEA342AD0E9142.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdbea342ad0e9142(regime);
                    bencher.iter(|| native_bdbea342ad0e9142(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDBEA342AD0E9142.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdbea342ad0e9142(regime);
                    bencher.iter(|| rust_bdbea342ad0e9142(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDBEA342AD0E9142.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdbea342ad0e9142(regime);
                    bencher.iter(|| reference_bdbea342ad0e9142(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCA1ECABF6EFF904.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cca1ecabf6eff904(regime);
                    bencher.iter(|| native_cca1ecabf6eff904(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCA1ECABF6EFF904.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cca1ecabf6eff904(regime);
                    bencher.iter(|| rust_cca1ecabf6eff904(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCA1ECABF6EFF904.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cca1ecabf6eff904(regime);
                    bencher.iter(|| reference_cca1ecabf6eff904(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A123B135A0675564.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a123b135a0675564(regime);
                    bencher.iter(|| native_a123b135a0675564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A123B135A0675564.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a123b135a0675564(regime);
                    bencher.iter(|| rust_a123b135a0675564(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A123B135A0675564.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a123b135a0675564(regime);
                    bencher.iter(|| reference_a123b135a0675564(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7A23F9C64A77BABE , RUST_7A23F9C64A77BABE , REFERENCE_7A23F9C64A77BABE , NATIVE_B468D080FB8305E8 , RUST_B468D080FB8305E8 , REFERENCE_B468D080FB8305E8 , NATIVE_70D04715CFFCB760 , RUST_70D04715CFFCB760 , REFERENCE_70D04715CFFCB760 , RUST_0EC383788C22A8F7 , REFERENCE_0EC383788C22A8F7 , RUST_C82A093E221017DC , REFERENCE_C82A093E221017DC , RUST_5A2FCD2E7F690882 , REFERENCE_5A2FCD2E7F690882 , RUST_91C0AFC6968C6D6C , REFERENCE_91C0AFC6968C6D6C , RUST_E390B95A59126E99 , REFERENCE_E390B95A59126E99 , NATIVE_C322A6A12F250203 , RUST_C322A6A12F250203 , REFERENCE_C322A6A12F250203 , NATIVE_0729280C5E105F06 , RUST_0729280C5E105F06 , REFERENCE_0729280C5E105F06 , RUST_F82C3915F0832CD9 , REFERENCE_F82C3915F0832CD9 , NATIVE_39369E9F5A4853A1 , RUST_39369E9F5A4853A1 , REFERENCE_39369E9F5A4853A1 , RUST_8B27F3FD1F642365 , REFERENCE_8B27F3FD1F642365 , NATIVE_A2784BD41A33D4AB , RUST_A2784BD41A33D4AB , REFERENCE_A2784BD41A33D4AB , NATIVE_BCEE5FB34D438CC3 , RUST_BCEE5FB34D438CC3 , REFERENCE_BCEE5FB34D438CC3 , NATIVE_BD51186846774285 , RUST_BD51186846774285 , REFERENCE_BD51186846774285 , NATIVE_C2145F04CA581B15 , RUST_C2145F04CA581B15 , REFERENCE_C2145F04CA581B15 , NATIVE_E363ED269D583568 , RUST_E363ED269D583568 , REFERENCE_E363ED269D583568 , NATIVE_F023E5EAC9A6F730 , RUST_F023E5EAC9A6F730 , REFERENCE_F023E5EAC9A6F730 , RUST_58FB13113576D332 , REFERENCE_58FB13113576D332 , RUST_258785AE36417499 , REFERENCE_258785AE36417499 , RUST_495E353EA77F0993 , REFERENCE_495E353EA77F0993 , RUST_AC3CFE85A4655C37 , REFERENCE_AC3CFE85A4655C37 , NATIVE_D61C50F02D059399 , RUST_D61C50F02D059399 , REFERENCE_D61C50F02D059399 , NATIVE_3028A7971863D2D3 , RUST_3028A7971863D2D3 , REFERENCE_3028A7971863D2D3 , NATIVE_911410E57CEABFC2 , RUST_911410E57CEABFC2 , REFERENCE_911410E57CEABFC2 , NATIVE_B20EA5107D9554DC , RUST_B20EA5107D9554DC , REFERENCE_B20EA5107D9554DC , RUST_73449688C65D6FF7 , REFERENCE_73449688C65D6FF7 , RUST_0661CC4D72A97DF6 , REFERENCE_0661CC4D72A97DF6 , NATIVE_BDBEA342AD0E9142 , RUST_BDBEA342AD0E9142 , REFERENCE_BDBEA342AD0E9142 , NATIVE_CCA1ECABF6EFF904 , RUST_CCA1ECABF6EFF904 , REFERENCE_CCA1ECABF6EFF904 , NATIVE_A123B135A0675564 , RUST_A123B135A0675564 , REFERENCE_A123B135A0675564] , } , } ,);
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
